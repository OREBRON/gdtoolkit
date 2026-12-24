//! `gdtoolkit hook`: lets coding agents check their own changes at the end of each turn.

use std::{env, process::ExitCode};

use anyhow::Result;
use clap::Subcommand;

use crate::hook::agents::Chosen;

mod agents;
mod compare;
mod handlers;
mod hash;
mod input;
mod install;
mod project;
mod reason;
mod replace;
mod run;
mod settings;
mod snapshot;
mod store;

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
    /// Compare the code with the last turn; the agents call this, with JSON on stdin
    Run,
}

impl Hook {
    pub async fn execute(&self) -> Result<()> {
        match self {
            Self::Install(chosen) => install::install(chosen),
            Self::Uninstall(chosen) => install::uninstall(chosen),
            Self::Run => run::run().await,
        }
    }
}

/// The exit code of an error. The agents take 2 from a hook as an order to go on working, so
/// `hook run` must never end with it, not even if its arguments are wrong.
pub fn failure() -> ExitCode {
    let is_run = env::args_os().skip(1).take(2).eq(["hook", "run"]);
    ExitCode::from(if is_run { 1 } else { 2 })
}
