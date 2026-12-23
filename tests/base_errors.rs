//! `--base` never takes a problem for "nothing changed" and says what to do about it.

mod common;

use std::fs;

use common::{assert_mentions, command, error, function, git::Repo, message, project, run};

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

/// `v1` is a tag for the first commit and a branch at the second one.
fn repo_with_two_v1(name: &str) -> Repo {
    let repo = Repo::new(name, &[("a.gd", &function("bad", 3))]);
    repo.git(&["tag", "v1"]);
    repo.write("a.gd", &function("bad", 2));
    repo.commit();
    repo.git(&["branch", "v1"]);
    repo.write("a.gd", &function("bad", 4));
    repo
}

#[test]
fn a_name_for_both_a_branch_and_a_tag_is_ambiguous() {
    let repo = repo_with_two_v1("base-ambiguous");
    for warn in ["true", "false"] {
        repo.git(&["config", "core.warnAmbiguousRefs", warn]);
        let mut command = command(&repo.folder, &["--base", "v1"]);
        command.env("LC_ALL", "de_DE.UTF-8").env("LANGUAGE", "de");
        let message = message(command);
        for text in ["ambiguous", "refs/heads/v1", "refs/tags/v1"] {
            assert_mentions(&message, text);
        }
    }
}

/// Git prefers these names, so without a check nothing would seem to have changed.
#[test]
fn other_names_cannot_hide_the_base() {
    for (base, hiding) in [
        ("origin/main", "refs/heads/origin/main"),
        ("origin/main", "refs/tags/origin/main"),
        ("main", "refs/main"),
        ("main", "main"),
    ] {
        let repo = repo("base-hidden");
        repo.git(&["update-ref", "refs/remotes/origin/main", "main"]);
        repo.git(&["checkout", "-q", "-b", "topic"]);
        repo.commit();
        let (code, _) = run(&repo.folder, &["--base", base]);
        assert_eq!(code, 1, "{base} is not hidden yet");
        repo.git(&["update-ref", hiding, "HEAD"]);
        let message = error(&repo.folder, &["--base", base]);
        assert_mentions(&message, &format!("`{base}` is ambiguous"));
    }
}

#[test]
fn full_names_are_not_ambiguous() {
    let repo = repo_with_two_v1("base-full-name");
    for (base, was) in [("refs/tags/v1", 3), ("refs/heads/v1", 2)] {
        let (code, output) = run(&repo.folder, &["--base", base]);
        assert_eq!(code, 1, "{output}");
        let finding = format!("\na.gd:1 bad: cognitive 4 (was {was})\n");
        assert!(output.ends_with(&finding), "{output}");
    }
}

#[test]
fn a_branch_and_a_tag_for_the_same_commit_are_not_ambiguous() {
    let repo = repo("base-same-commit");
    repo.git(&["branch", "v1"]);
    // Has an id of its own, unlike a plain tag
    repo.git(&["tag", "-a", "-m", "Version 1", "v1"]);
    let (code, output) = run(&repo.folder, &["--base", "v1"]);
    assert_eq!(code, 1, "{output}");
    assert!(output.contains("cognitive 4 (was 3)"), "{output}");
}
