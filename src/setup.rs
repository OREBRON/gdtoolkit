//! What has to be known before code is checked: the limits, and which files count.

use std::path::Path;

use anyhow::Result;

use crate::{
    cli::Cli,
    config::Config,
    exclude::Excludes,
    files::{self, Filter},
    flags,
    limits::Limits,
};

pub struct Setup {
    pub limits: Limits,
    pub filter: Filter,
}

impl Setup {
    /// Combines the command line, the feature flags and the settings of the project.
    pub async fn load(cli: &Cli) -> Result<Self> {
        let config = Config::find(&cli.paths[0])?;
        let flags = flags::load(&config).await?;
        let mut excludes = Excludes::default();
        excludes.add(&files::canonical(Path::new("."))?, &cli.exclude)?;
        excludes.add(&config.folder, &config.exclude)?;
        Ok(Self {
            limits: cli.limits(&flags),
            filter: Filter {
                shaders: flags.shader_analysis,
                addons: cli.include_addons || config.include_addons,
                excludes,
            },
        })
    }
}
