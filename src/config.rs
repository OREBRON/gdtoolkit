use std::{
    fs,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};
use serde::Deserialize;

use crate::{
    files::canonical,
    metric::{Metric, Scores},
};

const FILE_NAME: &str = "gdtoolkit.toml";

/// Settings that a project keeps in its `gdtoolkit.toml`
#[derive(Default, Deserialize)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Config {
    /// Patterns relative to `folder`
    pub exclude: Vec<String>,
    pub include_addons: bool,
    limits: Scores,
    /// Where the file was found
    #[serde(skip)]
    pub folder: PathBuf,
}

impl Config {
    /// Reads the nearest file in the folder of `path` or above it.
    pub fn find(path: &Path) -> Result<Self> {
        let path = canonical(path)?;
        let is_project = |folder: &&Path| folder.join(FILE_NAME).is_file();
        path.ancestors()
            .find(is_project)
            .map_or_else(|| Ok(Self::default()), Self::load)
    }

    pub fn limit(&self, metric: Metric) -> u32 {
        let configured = self.limits.get(&metric).copied();
        configured.unwrap_or(metric.default_limit())
    }

    fn load(folder: &Path) -> Result<Self> {
        let file = folder.join(FILE_NAME);
        let text =
            fs::read_to_string(&file).with_context(|| format!("cannot read {}", file.display()))?;
        let config =
            toml::from_str::<Self>(&text).with_context(|| format!("invalid {}", file.display()))?;
        Ok(Self {
            folder: folder.to_path_buf(),
            ..config
        })
    }
}
