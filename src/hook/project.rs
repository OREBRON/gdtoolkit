//! Finds the project that an agent works in.

use std::{
    env, fs,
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
    let mut folders: Vec<_> = cwd
        .ancestors()
        .filter(|folder| folder.parent().is_some() && !is_home(folder))
        .collect();
    // It can be inside the main checkout, but that has other versions of the files.
    if let Some(worktree) = folders.iter().position(|folder| is_worktree(folder)) {
        folders.truncate(worktree + 1);
    }
    let installed = folders.iter().find(|folder| is_installed(folder));
    let project = installed.or_else(|| folders.iter().find(|f| f.join(".git").exists()));
    project.map(|folder| folder.to_path_buf())
}

/// Whether git made `folder` with `git worktree add`. Its `.git` is a file with a path.
fn is_worktree(folder: &Path) -> bool {
    let link = fs::read_to_string(folder.join(".git"));
    link.is_ok_and(|link| link.contains("/worktrees/"))
}

/// Whether one of the agents has our hook in `folder`. A file that is not valid has no hooks.
fn is_installed(folder: &Path) -> bool {
    [CLAUDE, CODEX].iter().any(|agent| {
        let settings = Settings::read(&folder.join(agent.file));
        settings.is_ok_and(|settings| handlers::is_in(&settings.content))
    })
}
