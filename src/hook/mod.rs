//! `gdtoolkit hook`: lets coding agents check their own changes at the end of each turn.

use anyhow::Result;
use clap::Subcommand;

use crate::hook::agents::Chosen;

mod agents;
mod handlers;
mod install;
mod settings;

/// `hook` as a command of [`Cli`](crate::cli::Cli)
#[derive(Subcommand)]
pub enum Command {
    /// Let Claude Code and Codex check their own changes at the end of each turn
    // Hidden, because the usage in every error message would get longer otherwise
    #[command(subcommand, hide = true)]
    Hook(Hook),
}

#[derive(Subcommand)]
pub enum Hook {
    /// Add the hook to the settings of the project in the current folder
    Install(Chosen),
    /// Remove the hook from these settings again
    Uninstall(Chosen),
}

impl Hook {
    pub fn execute(&self) -> Result<()> {
        match self {
            Self::Install(chosen) => install::install(chosen),
            Self::Uninstall(chosen) => install::uninstall(chosen),
        }
    }
}
