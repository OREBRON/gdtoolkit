//! Known violations, stored as JSON: file -> function -> metric -> score.

use std::{
    collections::BTreeMap,
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::{analysis::Analysis, limits::Limits, metric::Scores};

/// The scores recorded for each function of a file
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

    /// Adds the functions of `path` that exceed `limits`.
    pub fn record(&mut self, path: &Path, analysis: &Analysis, limits: &Limits) -> Result<()> {
        let over_limit = analysis
            .functions
            .iter()
            .filter(|f| limits.exceeded_by(&f.scores));
        let known: Known = over_limit
            .map(|f| (f.name.clone(), f.scores.clone()))
            .collect();
        if !known.is_empty() {
            self.files.insert(self.key(path)?, known);
        }
        Ok(())
    }

    /// The functions recorded for `path`
    pub fn known(&self, path: &Path) -> Result<Known> {
        Ok(self
            .files
            .get(&self.key(path)?)
            .cloned()
            .unwrap_or_default())
    }

    /// The number of recorded functions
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

fn canonical(path: &Path) -> Result<PathBuf> {
    path.canonicalize()
        .with_context(|| format!("cannot resolve {}", path.display()))
}
