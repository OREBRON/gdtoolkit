//! `--base` finds the right repository from anywhere, copes with any file name and changes nothing.

mod common;

use std::fs;

use common::{
    command, function,
    git::{Repo, assert_nothing_changed},
    project, run,
};

#[test]
fn the_current_folder_does_not_matter() {
    let bad = function("bad", 3);
    let repo = Repo::new("base-places", &[("src/a.gd", &bad), ("b.gd", &bad)]);
    repo.write("src/a.gd", &function("bad", 4));
    repo.write("b.gd", &function("bad", 4));
    fs::create_dir_all(repo.folder.join("empty")).unwrap();
    let absolute = repo.folder.join("src").to_str().unwrap().to_owned();
    for (folder, path, shown) in [
        ("src", ".", "a.gd"),
        ("empty", "../src/a.gd", "../src/a.gd"),
        ("..", "base-places/src", "base-places/src/a.gd"),
        ("..", &absolute, "base-places/src/a.gd"),
    ] {
        let (code, output) = run(&repo.folder.join(folder), &[path, "--base", "main"]);
        assert_eq!(code, 1, "{output}");
        let verdict = "FAIL: 1 over the limit in 1 changed files.\n";
        assert!(output.starts_with(verdict), "{output}");
        let finding = format!("{shown}:1 bad: cognitive 4 (was 3)\n");
        assert!(output.ends_with(&finding), "{output}");
    }
}

#[test]
fn linked_worktrees_have_their_own_files() {
    let repo = Repo::new("base-worktree", &[("a.gd", &function("bad", 3))]);
    repo.git(&["worktree", "add", "-q", "-b", "topic", "linked"]);
    let linked = repo.folder.join("linked");
    assert_nothing_changed(run(&linked, &["--base", "main"]));
    repo.write("linked/a.gd", &function("bad", 4));
    let (code, output) = run(&linked, &["--base", "main"]);
    assert_eq!(code, 1);
    let finding = "\na.gd:1 bad: cognitive 4 (was 3)\n";
    assert!(output.ends_with(finding), "{output}");
}

#[test]
fn files_of_a_nested_repository_are_new() {
    let outer = Repo::new("base-nested", &[("a.gd", "")]);
    Repo::new("base-nested/inner", &[("b.gd", &function("bad", 3))]);
    let assert_new = || {
        let (code, output) = outer.check(&[]);
        assert_eq!(code, 1, "{output}");
        let finding = "\ninner/b.gd:1 bad: cognitive 3\n";
        assert!(output.ends_with(finding), "{output}");
    };
    assert_new();
    // Records only the commit of the nested repository, not its files
    outer.commit();
    assert_new();
    // The first path decides which repository is used.
    assert_nothing_changed(outer.check(&["inner"]));
}

#[test]
fn unusual_file_names_are_found_in_the_base() {
    let files = [
        "a b.gd",
        "gr\u{f6}\u{df}e.gd",
        "[x].gd",
        "\u{654c}/\u{4eba} 1.gd",
    ];
    let bad = function("bad", 3) + &function("long", 9);
    let repo = Repo::new("base-names", &files.map(|file| (file, &*bad)));
    assert_nothing_changed(repo.check(&[]));
    let worse = function("bad", 4) + &function("long", 9);
    for file in files {
        repo.write(file, &worse);
        let moved = format!("moved {}", file.replace('/', " "));
        for path in [file, &moved] {
            let (code, output) = repo.check(&[path]);
            assert_eq!(code, 1, "{output}");
            let finding = format!("\n{path}:1 bad: cognitive 4 (was 3)\n");
            assert!(output.ends_with(&finding), "{output}");
            if path == file {
                repo.git(&["mv", file, &moved]);
            }
        }
    }
}

#[cfg(unix)]
#[test]
fn a_link_can_lead_to_the_repository() {
    let bad = function("bad", 3);
    let parent = project("base-alias", &bad);
    Repo::new("base-alias/real", &[("a.gd", &bad)]);
    std::os::unix::fs::symlink("real", parent.join("alias")).unwrap();
    assert_nothing_changed(run(&parent, &["--base", "main", "alias"]));
}

/// Git stores the path that a link points to, not the content of that file.
#[cfg(unix)]
#[test]
fn a_committed_link_is_not_a_change() {
    let repo = Repo::new("base-link", &[("a.gd", &function("bad", 3))]);
    std::os::unix::fs::symlink("a.gd", repo.folder.join("link.gd")).unwrap();
    repo.commit();
    assert_nothing_changed(repo.check(&[]));
}

#[test]
fn the_repository_is_not_changed() {
    let bad = function("bad", 3);
    let repo = Repo::new("base-read-only", &[("a.gd", &bad), ("b.gd", &bad)]);
    // The same content with another time: git would like to note that in the index
    repo.date_back("a.gd");
    repo.write("b.gd", &function("bad", 4));
    repo.write("c.gd", &function("bad", 5));
    let state = || {
        let index = fs::read(repo.folder.join(".git/index")).unwrap();
        (index, repo.git(&["count-objects"]))
    };
    let before = state();
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1);
    let verdict = "FAIL: 2 over the limit in 2 changed files.\n";
    assert!(output.starts_with(verdict), "{output}");
    assert!(state() == before, "the index or the objects are different");
}

/// The number of git processes needed to check this many changed and new files
fn processes(name: &str, files: usize) -> usize {
    let repo = Repo::new(name, &[("z.gd", "")]);
    let write = |kind: &str, ifs| {
        for i in 0..files {
            repo.write(&format!("{kind}{i}.gd"), &function(&format!("f{i}"), ifs));
        }
    };
    write("changed", 3);
    repo.commit();
    write("changed", 4);
    write("new", 5);
    let trace = repo.folder.join("trace.log");
    let mut command = command(&repo.folder, &["--base", "main"]);
    let output = command.env("GIT_TRACE2_EVENT", &trace).output().unwrap();
    assert_eq!(output.status.code(), Some(1));
    let events = fs::read_to_string(trace).unwrap();
    events.matches("\"event\":\"start\"").count()
}

#[test]
fn the_number_of_git_processes_does_not_grow_with_the_files() {
    let (few, many) = (processes("base-few", 2), processes("base-many", 20));
    assert_eq!(few, many);
}
