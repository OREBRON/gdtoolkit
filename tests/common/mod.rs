//! Runs the binary on small projects.

// Not every test file uses every helper.
#![allow(dead_code)]

pub mod git;
pub mod hook;
pub mod settings;

use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// A function with cognitive complexity 1 per `if`.
pub fn function(name: &str, ifs: usize) -> String {
    format!("func {name}(a):\n{}", "\tif a:\n\t\tpass\n".repeat(ifs))
}

/// Creates a project without anything left from an earlier run.
pub fn project(name: &str, source: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    if folder.exists() {
        fs::remove_dir_all(&folder).unwrap();
    }
    fs::create_dir_all(folder.join("src")).unwrap();
    edit(&folder, source);
    folder
}

pub fn edit(folder: &Path, source: &str) {
    fs::write(folder.join("src/a.gd"), source).unwrap();
}

/// Runs the binary inside `folder` with a cognitive limit of 1.
pub fn run(folder: &Path, args: &[&str]) -> (i32, String) {
    let output = command(folder, args).output().unwrap();
    let text = [output.stdout, output.stderr].concat();
    (
        output.status.code().unwrap(),
        String::from_utf8(text).unwrap().replace('\\', "/"),
    )
}

/// What `run` starts
pub fn command(folder: &Path, args: &[&str]) -> Command {
    let mut command = Command::new(env!("CARGO_BIN_EXE_gdtoolkit"));
    git::isolate(&mut command);
    command
        .current_dir(folder)
        .args(["--max-cognitive", "1"])
        .args(args);
    command
}

/// The message of a run that has to end with exit code 2
pub fn error(folder: &Path, args: &[&str]) -> String {
    message(command(folder, args))
}

pub fn message(mut command: Command) -> String {
    let output = command.output().unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    let report = String::from_utf8_lossy(&output.stdout);
    assert_eq!(output.status.code(), Some(2), "{message}{report}");
    assert_eq!(output.stdout, b"", "errors belong on stderr");
    // clap also ends with 2 when it does not know the option.
    assert!(!message.contains("unexpected argument"), "{message}");
    message
}

pub fn assert_mentions(message: &str, text: &str) {
    let found = message.to_lowercase().contains(&text.to_lowercase());
    assert!(found, "{message}");
}
