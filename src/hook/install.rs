//! `gdtoolkit hook install` and `uninstall`, for the project in the current folder.

use std::path::Path;

use anyhow::Result;

use crate::hook::{
    agents::{Agent, Chosen},
    handlers,
    settings::Settings,
};

pub fn install(chosen: &Chosen) -> Result<()> {
    for (Agent { name, file }, mut settings) in read(chosen)? {
        if handlers::add(&mut settings.content) {
            settings.write()?;
            println!("{name}: added to {file}");
        } else {
            println!("{name}: already in {file}");
        }
    }
    print!(
        "Start the agent in this folder. Commit the files, or git worktrees will not have the hook."
    );
    if chosen.has_codex() {
        print!(" Codex runs the hook only after you approved it once: type /hooks in Codex.");
    }
    println!();
    Ok(())
}

pub fn uninstall(chosen: &Chosen) -> Result<()> {
    for (Agent { name, file }, mut settings) in read(chosen)? {
        if !handlers::remove(&mut settings.content) {
            println!("{name}: not in {file}");
            continue;
        }
        if settings.content.is_empty() {
            settings.delete()?;
        } else {
            settings.write()?;
        }
        println!("{name}: removed from {file}");
    }
    Ok(())
}

/// Reads all files before the first one is changed: a mistake in one must not leave the others
/// half done.
fn read(chosen: &Chosen) -> Result<Vec<(Agent, Settings)>> {
    let agents = chosen.agents().into_iter();
    agents
        .map(|agent| Settings::read(Path::new(agent.file)).map(|settings| (agent, settings)))
        .collect()
}
