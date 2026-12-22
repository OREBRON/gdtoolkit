//! Compares the working tree with a commit: which files changed, and what they scored there.

use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::{
    analysis,
    baseline::Known,
    files::own_path,
    git::{self, Git},
    language::Language,
    moves::Moves,
    revision,
    snapshot::{Snapshot, unix_lines},
};

/// What the working tree is compared with
pub struct Base {
    git: Git,
    commit: String,
    /// The top folder of the repository
    root: PathBuf,
    snapshot: Snapshot,
    /// Only searched when a file is not in the base
    moves: Option<Moves>,
}

impl Base {
    /// The last commit that HEAD has in common with `reference`, in the repository around `path`
    pub fn open(path: &Path, reference: &str) -> Result<Self> {
        let git = Git::at(path);
        let root = revision::root(&git, path)?;
        let commit = revision::merge_base(&git, reference)?;
        Ok(Self {
            snapshot: Snapshot::open(&git, &commit)?,
            git,
            commit,
            root,
            moves: None,
        })
    }

    /// The scores of `path` in the base, empty for a new file, or `None` if nothing changed
    pub fn known(&mut self, path: &Path, language: Language) -> Result<Option<Known>> {
        let inside = self.inside(path)?;
        // Read the file itself: the index can claim that a changed file is unchanged.
        let content = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        let content = unix_lines(content);
        if self.is_same_link(path, &inside, &content)? {
            return Ok(None);
        }
        let old = match self.snapshot.content(&inside)? {
            Some(old) => Some(old),
            None => self.moved(&inside, &content)?,
        };
        match old {
            Some(old) if old == content => Ok(None),
            Some(old) => scores(&old, language).map(Some),
            None => Ok(Some(Known::new())),
        }
    }

    /// Whether `path` is a link that leads to the same path as in the base.
    /// Where links are not supported, git writes that path into a normal file.
    fn is_same_link(&mut self, path: &Path, inside: &Path, content: &[u8]) -> Result<bool> {
        let target = self.snapshot.target(inside)?;
        Ok(target.is_some_and(|target| match path.read_link() {
            Ok(now) => now == git::path(&target),
            Err(_) => target == content,
        }))
    }

    /// What `path` contained, which now has `content`, if the base knows it by another path
    fn moved(&mut self, path: &Path, content: &[u8]) -> Result<Option<Vec<u8>>> {
        let moves = self.moves()?;
        let old = match moves.spelling(path) {
            None if moves.is_moved(content) => return Ok(Some(content.to_vec())),
            None => moves.old_path(path),
            spelling => spelling,
        };
        let old = old.map(Path::to_path_buf);
        old.map_or(Ok(None), |old| self.snapshot.content(&old))
    }

    fn moves(&mut self) -> Result<&Moves> {
        let moves = match self.moves.take() {
            Some(moves) => moves,
            None => Moves::find(&self.git, &self.commit, &mut self.snapshot, &self.root)?,
        };
        Ok(self.moves.insert(moves))
    }

    /// The path below the top folder of the repository, as git names it
    fn inside(&self, path: &Path) -> Result<PathBuf> {
        let real = own_path(path)?;
        let inside = real.strip_prefix(&self.root).ok().with_context(|| {
            let (path, root) = (path.display(), self.root.display());
            format!(
                "{path} lies outside the repository {root}; \
                 check it in a separate run or leave it out with --exclude"
            )
        })?;
        Ok(inside.to_path_buf())
    }
}

/// An old version that is not valid UTF-8 can still be measured: the rest of it counts.
fn scores(content: &[u8], language: Language) -> Result<Known> {
    let analysis = analysis::analyze(&String::from_utf8_lossy(content), language)?;
    Ok(analysis
        .entries()
        .map(|entry| (entry.name.clone(), entry.scores.clone()))
        .collect())
}
