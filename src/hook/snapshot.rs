//! What each file of a project was like when the agent started or last stopped.

use std::collections::{BTreeMap, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::old::Old;

/// Has to change with the content of the file, so that no version misreads another one's.
const FORMAT: u32 = 1;

#[derive(Serialize, Deserialize)]
pub struct Snapshot {
    format: u32,
    /// By path below the project folder
    files: BTreeMap<String, Version>,
}

#[derive(Clone, Serialize, Deserialize)]
pub struct Version {
    /// Of the content
    pub hash: u64,
    pub measured: Old,
}

impl Snapshot {
    pub fn new(files: BTreeMap<String, Version>) -> Self {
        let format = FORMAT;
        Self { format, files }
    }

    /// Returns `None` if this is not a snapshot of this format.
    pub fn read(json: &[u8]) -> Option<Self> {
        let snapshot: Self = serde_json::from_slice(json).ok()?;
        (snapshot.format == FORMAT).then_some(snapshot)
    }

    pub fn get(&self, path: &str) -> Option<&Version> {
        self.files.get(path)
    }

    /// The files that are not among `paths` any more, by the hash of their content
    pub fn gone(&self, paths: &HashSet<String>) -> HashMap<u64, &Version> {
        let gone = self.files.iter().filter(|(path, _)| !paths.contains(*path));
        gone.map(|(_, version)| (version.hash, version)).collect()
    }
}
