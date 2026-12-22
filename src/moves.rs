//! Finds out where files come from that the base does not have under their own path.

use std::{
    collections::{HashMap, HashSet},
    path::{Path, PathBuf},
};

use anyhow::Result;

use crate::{
    git::{self, Git},
    snapshot::Snapshot,
};

/// The files that have another path than in the base
#[derive(Default)]
pub struct Moves {
    /// Path on disk -> path in the base, where both lead to the same file: the disk ignores
    /// case, or a link took the place of a folder
    spellings: HashMap<PathBuf, PathBuf>,
    /// What the files contained that are in the base but no longer in the working tree
    gone: HashSet<Vec<u8>>,
    /// New path -> old path, for files that were moved and edited
    renames: HashMap<PathBuf, PathBuf>,
}

impl Moves {
    /// Compares the working tree below `root` with `base`, the files of `commit`.
    pub fn find(git: &Git, commit: &str, base: &mut Snapshot, root: &Path) -> Result<Self> {
        let mut moves = Self::default();
        let mut gone = HashSet::new();
        for path in base.paths() {
            match on_disk(&root.join(path)) {
                Some(real) => moves.add_spelling(path, real.strip_prefix(root).ok()),
                None => {
                    gone.insert(path.to_path_buf());
                }
            }
        }
        for path in &gone {
            moves.gone.extend(base.content(path)?);
        }
        moves.renames = renames(git, commit)?;
        // A file that still exists was not renamed, whatever the index says.
        moves.renames.retain(|_, old| gone.contains(old));
        Ok(moves)
    }

    fn add_spelling(&mut self, path: &Path, real: Option<&Path>) {
        if let Some(real) = real.filter(|&real| real != path) {
            self.spellings.insert(real.into(), path.into());
        }
    }

    /// The path in the base that leads to the same file
    pub fn spelling(&self, path: &Path) -> Option<&Path> {
        self.spellings.get(path).map(PathBuf::as_path)
    }

    /// Whether a file with this content was moved without a change
    pub fn is_moved(&self, content: &[u8]) -> bool {
        self.gone.contains(content)
    }

    /// The path in the base of a file that git recognizes as renamed
    pub fn old_path(&self, path: &Path) -> Option<&Path> {
        self.renames.get(path).map(PathBuf::as_path)
    }
}

/// The real path of the file that `path` leads to, if there is one
fn on_disk(path: &Path) -> Option<PathBuf> {
    path.canonicalize().ok().filter(|real| real.is_file())
}

/// Git compares deleted with added files, so files that were not added are missing here.
/// Limited to code files, because comparing all assets of a project can take long.
/// `git diff` would do the same, but it rewrites the index and obeys more user settings.
fn renames(git: &Git, commit: &str) -> Result<HashMap<PathBuf, PathBuf>> {
    // Git gives up without an error above the limit. Its default of 1000 files is too low for
    // moving a whole project, and `diff.renameLimit` must not change the result.
    let options = ["-M", "-l10000", "-z", "--name-status", "--diff-filter=R"];
    let code = [":(top)*.gd", ":(top)*.gdshader", ":(top)*.gdshaderinc"];
    let args = [
        &["diff-index", "--ignore-submodules=all"],
        &options[..],
        &[commit, "--"],
        &code,
    ];
    let list = git.read(&args.concat())?;
    // Each rename is `R<similarity>`, the old and the new path.
    let fields: Vec<_> = list.split(|&b| b == 0).collect();
    let renames = fields.chunks_exact(3);
    Ok(renames
        .map(|rename| (git::path(rename[2]), git::path(rename[1])))
        .collect())
}
