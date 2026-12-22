//! Which base version belongs to a file that is not in the base under its own path.

mod common;

use common::{
    function,
    git::{Repo, assert_nothing_changed},
};

/// Long enough for git to recognize it after a small edit
fn long_file(ifs: usize) -> String {
    function("bad", ifs) + &function("long", 9)
}

/// `a.gd` was moved to `b.gd` with git, which reports a rename from now on.
fn moved(name: &str, ifs: usize) -> Repo {
    let repo = Repo::new(name, &[("a.gd", &long_file(3))]);
    repo.git(&["mv", "a.gd", "b.gd"]);
    repo.write("b.gd", &long_file(ifs));
    repo
}

fn assert_b_is_new(repo: &Repo, ifs: usize) {
    let status = repo.git(&["diff", "-M", "--name-status", "main"]);
    assert!(status.starts_with('R'), "git sees a rename: {status}");
    let (code, output) = repo.check(&["b.gd"]);
    assert_eq!(code, 1, "{output}");
    let findings: Vec<_> = output.lines().skip(2).collect();
    let bad = format!("b.gd:1 bad: cognitive {ifs}");
    let long = format!("b.gd:{} long: cognitive 9", 2 * ifs + 2);
    assert_eq!(findings, [long, bad], "{output}");
}

#[test]
fn a_renamed_file_is_a_copy_when_a_new_file_takes_its_old_path() {
    let repo = moved("base-replaced", 4);
    repo.write("a.gd", &function("small", 1));
    assert_b_is_new(&repo, 4);
    let (_, output) = repo.check(&["a.gd"]);
    let verdict = "PASS: 0 over the limit in 1 changed files.\n";
    assert!(output.starts_with(verdict), "{output}");
}

#[test]
fn a_renamed_file_is_a_copy_when_the_original_is_restored() {
    for (name, ifs) in [("base-restored", 4), ("base-restored-same", 3)] {
        let repo = moved(name, ifs);
        repo.write("a.gd", &long_file(3));
        assert_b_is_new(&repo, ifs);
        assert_nothing_changed(repo.check(&["a.gd"]));
    }
}

#[test]
fn a_file_that_only_left_the_index_still_exists() {
    for (name, ifs) in [("base-cached", 4), ("base-cached-same", 3)] {
        let repo = Repo::new(name, &[("a.gd", &long_file(3))]);
        repo.git(&["rm", "-q", "--cached", "a.gd"]);
        repo.write("b.gd", &long_file(ifs));
        repo.git(&["add", "b.gd"]);
        assert_b_is_new(&repo, ifs);
        assert_nothing_changed(repo.check(&["a.gd"]));
    }
}

#[test]
fn a_file_that_is_only_left_in_the_index_was_moved() {
    let repo = Repo::new("base-only-index", &[("a.gd", &long_file(3))]);
    repo.rename("a.gd", "b.gd");
    repo.write("b.gd", &long_file(4));
    repo.git(&["add", "b.gd"]);
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1, "{output}");
    let finding = "\nb.gd:1 bad: cognitive 4 (was 3)\n";
    assert!(output.ends_with(finding), "{output}");
}

/// Where the disk ignores case, the old path still leads to the file.
#[test]
fn a_new_spelling_given_with_git_keeps_the_base() {
    let repo = Repo::new("base-case-git", &[("Player.gd", &long_file(3))]);
    repo.git(&["mv", "Player.gd", "player.gd"]);
    assert_nothing_changed(repo.check(&[]));
    repo.write("player.gd", &long_file(4));
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1, "{output}");
    let finding = "\nplayer.gd:1 bad: cognitive 4 (was 3)\n";
    assert!(output.ends_with(finding), "{output}");
}

#[test]
fn a_new_spelling_on_disk_keeps_the_base_if_the_disk_ignores_case() {
    let repo = Repo::new("base-case", &[("Scripts/a.gd", &function("bad", 3))]);
    let ignores_case = repo.folder.join("SCRIPTS").exists();
    repo.rename("Scripts", "scripts");
    assert_nothing_changed(repo.check(&[]));
    repo.write("scripts/a.gd", &function("bad", 4));
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1, "{output}");
    let old = if ignores_case { " (was 3)" } else { "" };
    let finding = format!("\nscripts/a.gd:1 bad: cognitive 4{old}\n");
    assert!(output.ends_with(&finding), "{output}");
}

/// The same rule on a disk that keeps the spellings apart
#[cfg(unix)]
#[test]
fn a_base_path_that_leads_to_the_file_is_its_base() {
    let bad = function("bad", 3);
    let repo = Repo::new("base-linked", &[("old/a.gd", &bad), ("old/b.gd", &bad)]);
    repo.rename("old", "new");
    std::os::unix::fs::symlink("new", repo.folder.join("old")).unwrap();
    assert_nothing_changed(repo.check(&[]));
    repo.write("new/a.gd", &function("bad", 4));
    repo.write("new/c.gd", &function("added", 2));
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1, "{output}");
    let findings: Vec<_> = output.lines().skip(2).collect();
    let expected = [
        "new/a.gd:1 bad: cognitive 4 (was 3)",
        "new/c.gd:1 added: cognitive 2",
    ];
    assert_eq!(findings, expected, "{output}");
}
