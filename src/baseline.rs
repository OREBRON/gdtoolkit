//! Known violations, stored as JSON: file -> function -> metric -> score.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::{
    analysis::Analysis,
    files::canonical,
    limits::Limits,
    metric::Scores,
    tighten::{over_limit, tightened},
};

/// The scores recorded for each entry of a file
pub type Known = BTreeMap<String, Scores>;

pub struct Baseline {
    /// Paths are stored relative to the folder of the baseline file.
    root: PathBuf,
    files: BTreeMap<String, Known>,
}

impl Baseline {
    pub fn new(file: &Path) -> Result<Self> {
        let folder = file.parent().filter(|p| !p.as_os_str().is_empty());
        Ok(Self {
            root: canonical(folder.unwrap_or(Path::new(".")))?,
            files: BTreeMap::new(),
        })
    }

    pub fn load(file: &Path) -> Result<Self> {
        let json = fs::read_to_string(file)
            .with_context(|| format!("cannot read baseline {}", file.display()))?;
        let files = serde_json::from_str(&json)
            .with_context(|| format!("invalid baseline {}", file.display()))?;
        Ok(Self {
            files,
            ..Self::new(file)?
        })
    }

    pub fn save(&self, file: &Path) -> Result<()> {
        let json = serde_json::to_string_pretty(&self.files)? + "\n";
        fs::write(file, json).with_context(|| format!("cannot write {}", file.display()))
    }

    /// Adds the entries of `path` that exceed `limits`.
    pub fn record(&mut self, path: &Path, analysis: &Analysis, limits: &Limits) -> Result<()> {
        let known: Known = over_limit(analysis, limits)
            .map(|f| (f.name.clone(), f.scores.clone()))
            .collect();
        if !known.is_empty() {
            self.files.insert(self.key(path)?, known);
        }
        Ok(())
    }

    /// Lowers the scores recorded for `path` and drops what is within `limits` now.
    /// Never adds an entry or raises a score.
    pub fn tighten(&mut self, path: &Path, analysis: &Analysis, limits: &Limits) -> Result<()> {
        let key = self.key(path)?;
        // Functions may be missing or measured wrong after a syntax error.
        if analysis.syntax_error.is_some() {
            return Ok(());
        }
        let Some(old) = self.files.remove(&key) else {
            return Ok(());
        };
        let known = tightened(&old, analysis, limits);
        if !known.is_empty() {
            self.files.insert(key, known);
        }
        Ok(())
    }

    /// Drops the files that no longer exist.
    pub fn forget_deleted(&mut self) {
        let root = &self.root;
        self.files.retain(|file, _| {
            let relative: PathBuf = file.split('/').collect();
            root.join(relative).exists()
        });
    }

    /// The entries recorded for `path`
    pub fn known(&self, path: &Path) -> Result<Known> {
        Ok(self
            .files
            .get(&self.key(path)?)
            .cloned()
            .unwrap_or_default())
    }

    /// The number of recorded entries
    pub fn len(&self) -> usize {
        self.files.values().map(Known::len).sum()
    }

    pub fn is_empty(&self) -> bool {
        self.files.is_empty()
    }

    fn key(&self, path: &Path) -> Result<String> {
        let path = canonical(path)?;
        let relative = path.strip_prefix(&self.root).with_context(|| {
            let (path, root) = (path.display(), self.root.display());
            format!("{path} is outside the baseline folder {root}")
        })?;
        let parts: Vec<_> = relative.iter().map(|part| part.to_string_lossy()).collect();
        Ok(parts.join("/"))
    }
}
