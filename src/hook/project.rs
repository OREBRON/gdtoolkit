//! Finds the project that an agent works in.

use std::{
    env,
    path::{Path, PathBuf},
};

use anyhow::{Context, Result};

use crate::{
    files::canonical,
    hook::{
        agents::{CLAUDE, CODEX},
        handlers,
        settings::Settings,
    },
};

/// Makes the project folder around `cwd` the current folder, so that everything after it is
/// the same as for `gdtoolkit` started there. Returns `None` if there is no project.
pub fn enter(cwd: &Path) -> Result<Option<PathBuf>> {
    open(cwd)?;
    // An absolute path, and on Windows without the `\\?\` that `canonical` adds
    let Some(project) = find(&env::current_dir()?) else {
        return Ok(None);
    };
    open(&project)?;
    canonical(&project).map(Some)
}

fn open(folder: &Path) -> Result<()> {
    env::set_current_dir(folder).with_context(|| format!("cannot open {}", folder.display()))
}

fn find(cwd: &Path) -> Option<PathBuf> {
    let home = env::home_dir().and_then(|home| canonical(&home).ok());
    let is_home = |folder: &Path| home.is_some() && canonical(folder).ok() == home;
    let folders: Vec<_> = cwd
        .ancestors()
        .filter(|folder| folder.parent().is_some() && !is_home(folder))
        .collect();
    let installed = folders.iter().find(|folder| is_installed(folder));
    let project = installed.or_else(|| folders.iter().find(|f| f.join(".git").exists()));
    project.map(|folder| folder.to_path_buf())
}

/// Whether one of the agents has our hook in `folder`. A file that is not valid has no hooks.
fn is_installed(folder: &Path) -> bool {
    [CLAUDE, CODEX].iter().any(|agent| {
        let settings = Settings::read(&folder.join(agent.file));
        settings.is_ok_and(|settings| handlers::is_in(&settings.content))
    })
}
