//! What each file of a project was like when the agent started or last stopped.

use std::collections::{BTreeMap, BTreeSet, HashMap, HashSet};

use serde::{Deserialize, Serialize};

use crate::{
    baseline::Known,
    hook::{compare::Changes, hash::hash},
    old::Old,
};

/// Has to change with the content of the file, so that no version misreads another one's.
const FORMAT: u32 = 1;

#[derive(Default, Serialize, Deserialize)]
pub struct Snapshot {
    format: u32,
    /// By path below the project folder
    files: BTreeMap<String, Version>,
    /// Earlier versions in this session, as hashes of path and content
    seen: BTreeSet<u64>,
    /// Whether the last answer to the agent sent it back to work
    pub has_sent_back: bool,
}

/// Never the hash of a file, so that it is looked at again
const OUTDATED: u64 = 0;

#[derive(Clone, Serialize, Deserialize)]
pub struct Version {
    /// Of the content
    pub hash: u64,
    pub measured: Old,
    /// The scores before the session brought in a syntax error, while the file has one
    pub intact: Option<Known>,
}

impl Version {
    /// What the next version may score. After a mistake, functions can be missing or measured
    /// wrong, and they must not look new or worse once it is repaired.
    pub fn allowed(&self) -> Old {
        let mut allowed = self.measured.clone();
        if let Some(known) = &self.intact {
            allowed.raise_to(known);
        }
        allowed
    }

    /// The scores of the last version without a syntax error, if the hook has seen one
    pub fn last_intact(&self) -> Option<Known> {
        let is_intact = self.measured.syntax_error.is_none();
        let own = is_intact.then_some(&self.measured.scores);
        self.intact.as_ref().or(own).cloned()
    }
}

impl Snapshot {
    /// The snapshot that comes after this one
    pub fn next(&self, files: BTreeMap<String, Version>) -> Self {
        let is_old = |(path, version): &(&String, &Version)| {
            files.get(*path).is_none_or(|now| now.hash != version.hash)
        };
        let old = self.files.iter().filter(is_old);
        let old = old.map(|(path, version)| seen(path, version.hash));
        Self {
            format: FORMAT,
            seen: old.chain(self.seen.iter().copied()).collect(),
            files,
            has_sent_back: false,
        }
    }

    /// Returns `None` if this is not a snapshot of this format.
    pub fn read(json: &[u8]) -> Option<Self> {
        let snapshot: Self = serde_json::from_slice(json).ok()?;
        (snapshot.format == FORMAT).then_some(snapshot)
    }

    pub fn get(&self, path: &str) -> Option<&Version> {
        self.files.get(path)
    }

    /// Whether the file had this content before, for example until the agent changed the branch
    pub fn has_seen(&self, path: &str, hash: u64) -> bool {
        self.seen.contains(&seen(path, hash))
    }

    /// Takes over the old state of what the agent was not told, so that the next turn reports it.
    pub fn postpone(&mut self, before: &Self, changes: &Changes) {
        for finding in &changes.report.findings {
            let old = before.get(&finding.path).map(Version::allowed);
            let old = old.and_then(|mut old| old.scores.remove(&finding.name));
            if let Some(now) = self.files.get_mut(&finding.path) {
                now.hash = OUTDATED;
                let scores = &mut now.measured.scores;
                scores.insert(finding.name.clone(), old.unwrap_or_default());
            }
        }
        for path in &changes.broken {
            if let Some(now) = self.files.get_mut(path) {
                now.hash = OUTDATED;
                now.measured.syntax_error = None;
            }
        }
    }

    /// The files that are not among `paths` any more, by the hash of their content
    pub fn gone(&self, paths: &HashSet<String>) -> HashMap<u64, &Version> {
        let gone = self.files.iter().filter(|(path, _)| !paths.contains(*path));
        gone.map(|(_, version)| (version.hash, version)).collect()
    }
}

fn seen(path: &str, content: u64) -> u64 {
    hash(&[path.as_bytes(), &content.to_le_bytes()].join(&0))
}
