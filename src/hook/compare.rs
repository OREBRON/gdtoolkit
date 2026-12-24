//! Compares the project in the current folder with a snapshot.

use std::{
    collections::{BTreeMap, HashMap, HashSet},
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::{
    analysis,
    files::discover,
    hook::{
        hash::hash,
        snapshot::{Snapshot, Version},
    },
    language::Language,
    old::Old,
    report::Report,
    setup::Setup,
};

/// What changed since a snapshot
pub struct Changes {
    pub report: Report,
    /// The files with a syntax error that was not there before
    pub broken: Vec<String>,
}

struct Comparison<'a> {
    before: &'a Snapshot,
    gone: HashMap<u64, &'a Version>,
    changes: Changes,
}

/// Returns the changes and a new snapshot. Only looks into the files that changed.
pub fn compare(setup: &Setup, before: &Snapshot) -> Result<(Changes, Snapshot)> {
    let files = discover(&[PathBuf::from(".")], &setup.filter)?.files;
    let paths: HashSet<_> = files.iter().map(|(path, _)| key(path)).collect();
    let mut comparison = Comparison {
        before,
        gone: before.gone(&paths),
        changes: Changes {
            report: Report::of_changes(setup.limits.clone(), false),
            broken: Vec::new(),
        },
    };
    let versions = files
        .iter()
        .map(|(path, language)| Ok((key(path), comparison.add(path, *language)?)));
    let now = versions.collect::<Result<BTreeMap<_, _>>>()?;
    Ok((comparison.changes, before.next(now)))
}

impl Comparison<'_> {
    /// Returns what the new snapshot has to say about the file.
    fn add(&mut self, path: &Path, language: Language) -> Result<Version> {
        let source = fs::read(path).with_context(|| format!("cannot read {}", path.display()))?;
        let hash = hash(&source);
        let before = self.before.get(&key(path));
        let same = before.filter(|version| version.hash == hash);
        // It may also be a file that was moved here.
        if let Some(same) = same.or_else(|| self.gone.get(&hash).copied()) {
            self.changes.report.skip_unchanged();
            return Ok(same.clone());
        }
        let old = before.map(|version| version.measured.clone());
        let old = old.unwrap_or_default();
        // One file that is not valid UTF-8 must not stop the check of all others.
        let analysis = analysis::analyze(&String::from_utf8_lossy(&source), language)?;
        if self.before.has_seen(&key(path), hash) {
            self.changes.report.skip_unchanged();
            let measured = Old::from(analysis);
            return Ok(Version { hash, measured });
        }
        self.changes.report.add_changed(path, &analysis, &old);
        if analysis.syntax_error.is_some() && old.syntax_error.is_none() {
            self.changes.broken.push(key(path));
        }
        let mut measured = Old::from(analysis);
        if measured.syntax_error.is_some() {
            measured.complete_with(&old);
        }
        Ok(Version { hash, measured })
    }
}

/// The path as findings and warnings show it
fn key(path: &Path) -> String {
    path.display().to_string()
}
