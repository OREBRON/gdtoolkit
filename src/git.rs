//! Runs the `git` executable. Nothing here changes the repository.

use std::{
    path::{Path, PathBuf},
    process::{Command, Output},
};

use anyhow::{Context, Result, ensure};

use crate::files::folder;

/// Git sets the first ones for a hook. They would lead to the repository of the hook, or to a
/// wrong folder in it, instead of the repository of the checked files.
/// The last ones change what a pattern like `*.gd` matches.
const MISLEADING: [&str; 8] = [
    "GIT_DIR",
    "GIT_COMMON_DIR",
    "GIT_WORK_TREE",
    "GIT_INDEX_FILE",
    "GIT_OBJECT_DIRECTORY",
    "GIT_LITERAL_PATHSPECS",
    "GIT_GLOB_PATHSPECS",
    "GIT_NOGLOB_PATHSPECS",
];

const SETTINGS: [(&str, &str); 4] = [
    // Otherwise git may update the index while it only looks
    ("GIT_OPTIONAL_LOCKS", "0"),
    // `git replace` could give the base another content
    ("GIT_NO_REPLACE_OBJECTS", "1"),
    // Never go online for objects that a partial clone left out, nor ask for a password
    ("GIT_NO_LAZY_FETCH", "1"),
    ("GIT_TERMINAL_PROMPT", "0"),
];

/// The error when the `git` executable does not start
pub const NOT_STARTED: &str =
    "cannot run git, which --base needs; install it and make sure that it is in PATH";

/// Why git cannot read a part of the base, and what helps
pub const NOT_COMPLETE: &str =
    "the clone is partial or damaged, and a full one (without `--filter`) is needed";

/// Git for one repository
pub struct Git {
    folder: PathBuf,
}

impl Git {
    /// For the repository around `path`, a file or a folder.
    /// The path is not made canonical, because git cannot read the `\\?\` paths of Windows.
    pub fn at(path: &Path) -> Self {
        let folder = if path.is_dir() { path } else { folder(path) };
        Self {
            folder: folder.to_path_buf(),
        }
    }

    /// Git with these arguments, ready to be started
    pub fn command(&self, args: &[&str]) -> Command {
        let mut command = Command::new("git");
        command.arg("-C").arg(&self.folder);
        // This setting can name a program that git would run
        command.args(["-c", "core.fsmonitor=false"]).args(args);
        command.envs(SETTINGS);
        for name in MISLEADING {
            command.env_remove(name);
        }
        command
    }

    /// Runs git to its end. The caller has to look at the exit code.
    pub fn run(&self, args: &[&str]) -> Result<Output> {
        self.command(args).output().context(NOT_STARTED)
    }

    /// What git prints about the base. It is an error if git fails.
    pub fn read(&self, args: &[&str]) -> Result<Vec<u8>> {
        let output = self.run(args)?;
        ensure!(
            output.status.success(),
            "git {} failed: {NOT_COMPLETE} ({})",
            args[0],
            complaint(&output)
        );
        Ok(output.stdout)
    }
}

/// What git says about a failure
pub fn complaint(output: &Output) -> String {
    let text = String::from_utf8_lossy(&output.stderr);
    match text.trim() {
        "" => output.status.to_string(),
        text => text.to_owned(),
    }
}

/// A path as git prints it, which can be any bytes on Unix
#[cfg(unix)]
pub fn path(bytes: &[u8]) -> PathBuf {
    use std::{ffi::OsStr, os::unix::ffi::OsStrExt};
    OsStr::from_bytes(bytes).into()
}

/// A path as git prints it, always as UTF-8
#[cfg(not(unix))]
pub fn path(bytes: &[u8]) -> PathBuf {
    String::from_utf8_lossy(bytes).into_owned().into()
}
