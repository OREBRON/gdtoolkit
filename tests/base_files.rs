//! Which files `--base` takes for changed, and what it compares them with.

mod common;

use common::{
    function,
    git::{Repo, assert_nothing_changed},
    run,
};

/// Fails unless exactly these findings are reported.
fn assert_findings(repo: &Repo, args: &[&str], expected: &[&str]) {
    let (code, output) = repo.check(args);
    let found: Vec<_> = output.lines().skip(2).collect();
    assert_eq!(found, expected, "{output}");
    assert_eq!(code, i32::from(!expected.is_empty()));
}

/// Long enough for git to recognize it after a small edit
fn long_file(ifs: usize) -> String {
    function("bad", ifs) + &function("long", 9)
}

#[test]
fn unstaged_staged_and_committed_changes_count() {
    let repo = Repo::new("base-states", &[("a.gd", &function("bad", 3))]);
    repo.git(&["checkout", "-q", "-b", "topic"]);
    let worse = ["a.gd:1 bad: cognitive 4 (was 3)"];
    repo.write("a.gd", &function("bad", 4));
    assert_findings(&repo, &[], &worse);
    repo.git(&["add", "a.gd"]);
    assert_findings(&repo, &[], &worse);
    repo.commit();
    assert_findings(&repo, &[], &worse);
}

#[test]
fn untracked_files_are_new() {
    let repo = Repo::new("base-untracked", &[("a.gd", "")]);
    // Must not hide them from the check
    repo.git(&["config", "status.showUntrackedFiles", "no"]);
    repo.write("new/b.gd", &function("bad", 3));
    assert_findings(&repo, &[], &["new/b.gd:1 bad: cognitive 3"]);
}

#[test]
fn the_working_tree_counts_and_not_the_index() {
    let repo = Repo::new("base-tree", &[("a.gd", &function("bad", 3))]);
    repo.write("a.gd", &function("bad", 4));
    repo.git(&["add", "a.gd"]);
    repo.write("a.gd", &function("bad", 3));
    assert_nothing_changed(repo.check(&[]));
}

#[test]
fn later_commits_on_the_base_branch_are_not_ours() {
    let files = [("a.gd", &*function("bad", 3)), ("b.gd", "")];
    let repo = Repo::new("base-merge", &files);
    repo.git(&["branch", "topic"]);
    repo.write("a.gd", &function("bad", 2));
    repo.commit();
    repo.git(&["checkout", "-q", "topic"]);
    assert_nothing_changed(repo.check(&[]));
    repo.write("b.gd", &function("ours", 2));
    repo.commit();
    assert_findings(&repo, &[], &["b.gd:1 ours: cognitive 2"]);
}

#[test]
fn any_revision_can_be_the_base() {
    let repo = Repo::new("base-revision", &[("a.gd", &function("bad", 3))]);
    repo.git(&["tag", "v1"]);
    repo.write("a.gd", &function("bad", 4));
    repo.commit();
    assert_nothing_changed(run(&repo.folder, &["--base", "HEAD"]));
    for base in ["v1", "HEAD~1", &repo.git(&["rev-parse", "v1"])] {
        let (code, output) = run(&repo.folder, &["--base", base]);
        assert_eq!(code, 1, "{base}: {output}");
        assert!(output.contains("cognitive 4 (was 3)"), "{output}");
    }
}

#[test]
fn a_file_moved_with_git_is_compared_with_its_old_path() {
    let repo = Repo::new("base-git-mv", &[("a.gd", &long_file(3))]);
    repo.git(&["mv", "a.gd", "b.gd"]);
    assert_nothing_changed(repo.check(&[]));
    repo.write("b.gd", &long_file(4));
    let worse = ["b.gd:1 bad: cognitive 4 (was 3)"];
    assert_findings(&repo, &[], &worse);
    repo.git(&["checkout", "-q", "-b", "topic"]);
    repo.commit();
    assert_findings(&repo, &[], &worse);
}

#[test]
fn a_file_moved_without_git_and_not_edited_is_unchanged() {
    let repo = Repo::new("base-mv", &[("a.gd", &long_file(3))]);
    repo.rename("a.gd", "b.gd");
    assert_nothing_changed(repo.check(&[]));
}

#[test]
fn a_file_moved_without_git_and_edited_is_new_until_it_is_added() {
    let repo = Repo::new("base-mv-edit", &[("a.gd", &long_file(3))]);
    repo.rename("a.gd", "b.gd");
    repo.write("b.gd", &long_file(4));
    let new = ["b.gd:10 long: cognitive 9", "b.gd:1 bad: cognitive 4"];
    assert_findings(&repo, &[], &new);
    repo.git(&["add", "-A"]);
    assert_findings(&repo, &[], &["b.gd:1 bad: cognitive 4 (was 3)"]);
}

#[test]
fn a_copy_is_new() {
    let repo = Repo::new("base-copy", &[("a.gd", &function("bad", 3))]);
    // `git diff -M` must not look for copies because of this
    repo.git(&["config", "diff.renames", "copies"]);
    repo.write("b.gd", &function("bad", 3));
    assert_findings(&repo, &[], &["b.gd:1 bad: cognitive 3"]);
    repo.write("a.gd", &function("bad", 2));
    repo.git(&["add", "-A"]);
    assert_findings(&repo, &[], &["b.gd:1 bad: cognitive 3"]);
}

#[test]
fn marks_in_the_index_cannot_hide_a_change() {
    for mark in ["--assume-unchanged", "--skip-worktree"] {
        let repo = Repo::new("base-mark", &[("a.gd", &function("bad", 3))]);
        repo.git(&["update-index", mark, "a.gd"]);
        repo.write("a.gd", &function("bad", 4));
        assert_findings(&repo, &[], &["a.gd:1 bad: cognitive 4 (was 3)"]);
    }
}

#[test]
fn file_times_cannot_hide_a_change() {
    let repo = Repo::new("base-times", &[("b.gd", "")]);
    repo.git(&["config", "core.trustctime", "false"]);
    repo.write("a.gd", &function("old", 3));
    repo.date_back("a.gd");
    repo.commit();
    // Same size and time, so that `git status` reports nothing
    repo.write("a.gd", &function("new", 3));
    repo.date_back("a.gd");
    assert_findings(&repo, &[], &["a.gd:1 new: cognitive 3"]);
}

#[test]
fn line_endings_that_git_converts_are_not_a_change() {
    let repo = Repo::new("base-crlf", &[(".gitattributes", "*.gd eol=crlf\n")]);
    repo.write("a.gd", &function("bad", 3).replace('\n', "\r\n"));
    repo.commit();
    assert_nothing_changed(repo.check(&[]));
    repo.rename("a.gd", "b.gd");
    assert_nothing_changed(repo.check(&[]));
}

#[test]
fn an_ignored_file_given_by_the_user_is_new() {
    let repo = Repo::new("base-ignored", &[(".gitignore", "gen/\n")]);
    repo.write("gen/a.gd", &function("bad", 3));
    assert_nothing_changed(repo.check(&[]));
    assert_findings(&repo, &["gen/a.gd"], &["gen/a.gd:1 bad: cognitive 3"]);
}
