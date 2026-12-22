//! `--base` never takes a problem for "nothing changed" and says what to do about it.

mod common;

use std::{fs, path::Path, process::Command};

use common::{command, function, git::Repo, project};

/// The message of a run that has to end with exit code 2
fn error(folder: &Path, args: &[&str]) -> String {
    message(command(folder, args))
}

fn message(mut command: Command) -> String {
    let output = command.output().unwrap();
    let message = String::from_utf8(output.stderr).unwrap();
    assert_eq!(output.status.code(), Some(2), "{message}");
    assert_eq!(output.stdout, b"", "errors belong on stderr");
    // clap also ends with 2 when it does not know the option.
    assert!(!message.contains("unexpected argument"), "{message}");
    message
}

fn assert_mentions(message: &str, text: &str) {
    let found = message.to_lowercase().contains(&text.to_lowercase());
    assert!(found, "{message}");
}

fn repo(name: &str) -> Repo {
    let repo = Repo::new(name, &[("a.gd", &function("bad", 3))]);
    repo.write("a.gd", &function("bad", 4));
    repo
}

#[test]
fn a_baseline_cannot_be_combined_with_a_base() {
    let repo = repo("base-conflict");
    for option in ["--baseline", "--write-baseline"] {
        let message = error(&repo.folder, &["--base", "main", option, "known.json"]);
        assert_mentions(&message, "cannot be used with");
    }
    assert!(!repo.folder.join("known.json").exists());
}

#[test]
fn git_has_to_be_installed() {
    let repo = repo("base-no-git");
    let empty = repo.folder.join("empty");
    fs::create_dir_all(&empty).unwrap();
    let mut command = command(&repo.folder, &["--base", "main"]);
    command.env("PATH", empty);
    let message = message(command);
    assert_mentions(&message, "install");
}

#[test]
fn the_first_path_has_to_be_in_a_repository() {
    let folder = project("base-no-repository", &function("bad", 3));
    let message = error(&folder, &["--base", "main"]);
    assert_mentions(&message, "git repository");
}

#[test]
fn an_unknown_revision_is_named() {
    let repo = repo("base-unknown");
    let message = error(&repo.folder, &["--base", "no-such-branch"]);
    assert_mentions(&message, "no-such-branch");
    // As from an unset variable in a CI script
    error(&repo.folder, &["--base="]);
}

#[test]
fn errors_are_plain_text_in_every_format() {
    let repo = repo("base-format");
    let args = ["--base", "no-such-branch", "--format", "json"];
    let message = error(&repo.folder, &args);
    assert!(message.starts_with("error: "), "{message}");
}

#[test]
fn a_revision_is_never_an_option_for_git() {
    let repo = repo("base-option");
    for revision in ["--help", "--output=written", "-h"] {
        let message = error(&repo.folder, &[&format!("--base={revision}")]);
        assert_mentions(&message, revision);
    }
    assert!(!repo.folder.join("written").exists());
}

#[test]
fn a_repository_without_commits_has_no_base() {
    let repo = repo("base-unborn");
    repo.git(&["checkout", "-q", "--orphan", "unborn"]);
    error(&repo.folder, &["--base", "main"]);
    let message = error(&repo.folder, &["--base", "HEAD"]);
    assert_mentions(&message, "HEAD");
}

#[test]
fn a_missing_common_commit_names_the_fix() {
    let repo = repo("base-orphan");
    repo.git(&["checkout", "-q", "--orphan", "other"]);
    repo.commit();
    let message = error(&repo.folder, &["--base", "main"]);
    assert_mentions(&message, "fetch-depth: 0");
}

#[test]
fn a_shallow_clone_names_the_fix() {
    let repo = repo("base-shallow");
    repo.git(&["checkout", "-q", "-b", "topic"]);
    repo.commit();
    repo.git(&["checkout", "-q", "main"]);
    repo.write("b.gd", "");
    repo.commit();
    repo.git(&["checkout", "-q", "topic"]);
    // Cuts the history off, as `git clone --depth 1` does
    let tips = repo.git(&["rev-parse", "main", "topic"]) + "\n";
    repo.write(".git/shallow", &tips);
    let message = error(&repo.folder, &["--base", "main"]);
    assert_mentions(&message, "fetch-depth: 0");
}

#[test]
fn files_outside_the_repository_are_rejected() {
    project("base-outside", &function("bad", 3));
    let repo = repo("base-outside/repository");
    let message = error(&repo.folder, &[".", "../src/a.gd", "--base", "main"]);
    assert_mentions(&message, "outside");
}

#[test]
fn a_failing_git_command_does_not_pass() {
    let repo = repo("base-damaged");
    let tree = repo.git(&["rev-parse", "main^{tree}"]);
    // Without its tree the base commit exists, but its files cannot be listed.
    let objects = repo.folder.join(".git/objects");
    fs::rename(objects.join(&tree[..2]), objects.join("lost")).unwrap();
    error(&repo.folder, &["--base", "main"]);
}
