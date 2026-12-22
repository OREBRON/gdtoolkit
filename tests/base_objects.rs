//! Repositories that replace objects, leave some out or run commands.

mod common;

use common::{assert_mentions, error, function, git::Repo, run};

const WORSE: &str = "\na.gd:1 bad: cognitive 4 (was 3)\n";

#[test]
fn replaced_objects_do_not_change_the_base() {
    for object in ["main", "main:a.gd"] {
        let repo = Repo::new("base-replace", &[("a.gd", &function("bad", 3))]);
        repo.git(&["checkout", "-q", "-b", "other"]);
        repo.write("a.gd", &function("bad", 9));
        repo.commit();
        let other = object.replace("main", "other");
        repo.git(&["checkout", "-q", "main"]);
        repo.git(&["replace", object, &other]);
        repo.write("a.gd", &function("bad", 4));
        let (code, output) = repo.check(&[]);
        assert_eq!(code, 1, "{object}: {output}");
        assert!(output.ends_with(WORSE), "{object}: {output}");
    }
}

#[test]
fn the_file_system_monitor_is_not_started() {
    let repo = Repo::new("base-monitor", &[("a.gd", &function("bad", 3))]);
    repo.git(&["config", "core.fsmonitor", "echo started > monitor; :"]);
    repo.write("a.gd", &function("bad", 4));
    // Only a new file makes git look for renames.
    repo.write("b.gd", "");
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1, "{output}");
    assert!(output.ends_with(WORSE), "{output}");
    assert!(!repo.folder.join("monitor").exists());
}

/// A clone without the version of `a.gd` that is tagged `v1`
fn partial_clone(name: &str) -> Repo {
    let long = function("long", 9);
    let origin = Repo::new(name, &[("a.gd", &(function("bad", 3) + &long))]);
    origin.git(&["tag", "v1"]);
    origin.write("a.gd", &(function("bad", 4) + &long));
    origin.commit();
    origin.git(&["config", "uploadpack.allowFilter", "true"]);
    // Without `--no-local`, git ignores the filter for a repository on the same disk.
    let clone = [
        "clone",
        "-q",
        "--no-local",
        "--filter=blob:none",
        ".",
        "clone",
    ];
    origin.git(&clone);
    Repo {
        folder: origin.folder.join("clone"),
    }
}

/// Fails if the check gets the missing version from the origin or does not explain the problem.
fn assert_partial(repo: &Repo) {
    let objects = || repo.git(&["count-objects", "-v"]);
    let before = objects();
    let message = error(&repo.folder, &["--base", "v1"]);
    assert_eq!(objects(), before);
    assert_mentions(&message, "partial");
    assert_mentions(&message, "--filter");
}

#[test]
fn a_version_that_a_partial_clone_left_out_is_an_error() {
    assert_partial(&partial_clone("base-partial"));
}

#[test]
fn a_renamed_file_that_a_partial_clone_left_out_is_an_error() {
    let repo = partial_clone("base-partial-moved");
    repo.git(&["mv", "a.gd", "b.gd"]);
    assert_partial(&repo);
}

#[test]
fn a_partial_clone_works_if_nothing_is_missing() {
    let repo = partial_clone("base-partial-enough");
    repo.write("a.gd", &function("bad", 5));
    let (code, output) = run(&repo.folder, &["--base", "HEAD"]);
    assert_eq!(code, 1, "{output}");
    assert!(output.contains("bad: cognitive 5 (was 4)"), "{output}");
}
