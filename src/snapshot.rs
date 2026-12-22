//! The code files of a commit.

use std::{
    collections::{BTreeMap, HashSet},
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::{
    blobs::Blobs,
    git::{self, Git},
    language::Language,
};

/// Object ids by path below the top folder of the repository
type Ids = BTreeMap<PathBuf, String>;

/// Which code files a commit has, and what is in them
pub struct Snapshot {
    files: Ids,
    /// Symbolic links; git stores the path that they lead to as their content
    links: Ids,
    blobs: Blobs,
}

impl Snapshot {
    /// Lists the files of `commit`. Their contents are read when they are asked for.
    pub fn open(git: &Git, commit: &str) -> Result<Self> {
        let list = git.read(&["ls-tree", "-r", "-z", "--full-tree", commit])?;
        Ok(Self {
            files: code_files(&list, "100"),
            links: code_files(&list, "120"),
            blobs: Blobs::open(git)?,
        })
    }

    /// What `path` contained, if it was there
    pub fn content(&mut self, path: &Path) -> Result<Option<Vec<u8>>> {
        let id = self.files.get(path);
        id.map(|id| read(&mut self.blobs, path, id)).transpose()
    }

    /// The path that the link `path` led to, if it was there
    pub fn target(&mut self, path: &Path) -> Result<Option<Vec<u8>>> {
        let id = self.links.get(path);
        id.map(|id| read(&mut self.blobs, path, id)).transpose()
    }

    /// The contents of the files that are no longer below `root`
    pub fn gone(&mut self, root: &Path) -> Result<HashSet<Vec<u8>>> {
        self.files
            .iter()
            .filter(|(path, _)| !exists(&root.join(path)))
            .map(|(path, id)| read(&mut self.blobs, path, id))
            .collect()
    }
}

fn read(blobs: &mut Blobs, path: &Path, id: &str) -> Result<Vec<u8>> {
    let content = blobs
        .read(id)
        .with_context(|| format!("cannot read the base version of {}", path.display()))?;
    Ok(unix_lines(content))
}

/// Whether there is a file with exactly this path. A link does not count, nor does a name in
/// other case on a file system that ignores case: the file it leads to has its own path.
fn exists(path: &Path) -> bool {
    path.canonicalize().is_ok_and(|real| real == path)
}

/// The entries whose mode starts with `kind`, which is 100 for a file and 120 for a link
fn code_files(list: &[u8], kind: &str) -> Ids {
    let entries = list.split(|&b| b == 0);
    entries.filter_map(|entry| code_file(entry, kind)).collect()
}

/// Reads `MODE TYPE ID<tab>PATH`.
fn code_file(entry: &[u8], kind: &str) -> Option<(PathBuf, String)> {
    let tab = entry.iter().position(|&b| b == b'\t')?;
    let (head, path) = (str::from_utf8(&entry[..tab]).ok()?, &entry[tab + 1..]);
    let path = git::path(path);
    Language::from_path(&path)?;
    let (_, id) = head.strip_prefix(kind)?.split_once(" blob ")?;
    Some((path, id.to_owned()))
}

/// Git may check files out with other line endings than it stores. That is no change.
pub fn unix_lines(content: Vec<u8>) -> Vec<u8> {
    if !content.contains(&b'\r') {
        return content;
    }
    let is_kept = |&i: &usize| content[i] != b'\r' || content.get(i + 1) != Some(&b'\n');
    (0..content.len())
        .filter(is_kept)
        .map(|i| content[i])
        .collect()
}
