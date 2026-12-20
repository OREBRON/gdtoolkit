use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

const BAD: &str = "func bad(a, b, c, d, e, f):\n\tpass\n";

/// A project where every given file holds one violation.
fn project(name: &str, files: &[&str]) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR"))
        .join("project")
        .join(name);
    let _ = fs::remove_dir_all(&folder);
    for file in files {
        let path = folder.join(file);
        fs::create_dir_all(path.parent().unwrap()).unwrap();
        fs::write(path, BAD).unwrap();
    }
    folder
}

fn run(folder: &Path, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_gdtoolkit"))
        .current_dir(folder)
        .args(args)
        .output()
        .unwrap();
    let text = String::from_utf8([output.stdout, output.stderr].concat()).unwrap();
    (output.status.code().unwrap(), text.replace('\\', "/"))
}

/// The files with findings
fn files(folder: &Path, args: &[&str]) -> Vec<String> {
    let (_, output) = run(folder, args);
    let findings = output.lines().filter(|line| line.contains(" bad: "));
    findings
        .map(|line| line.split(':').next().unwrap().to_owned())
        .collect()
}

#[test]
fn tests_are_checked_by_default() {
    let folder = project("default", &["a.gd", "tests/t.gd"]);
    assert_eq!(files(&folder, &[]), ["a.gd", "tests/t.gd"]);
}

#[test]
fn exclude_works_like_gitignore() {
    let folder = project(
        "exclude",
        &["a.gd", "a_gen.gd", "tests/t.gd", "x/tests/deep/t.gd"],
    );
    assert_eq!(
        files(&folder, &["--exclude", "tests"]),
        ["a.gd", "a_gen.gd"]
    );
    let both = ["--exclude", "/tests", "--exclude", "*_gen.gd"];
    assert_eq!(files(&folder, &both), ["a.gd", "x/tests/deep/t.gd"]);
    assert_eq!(files(&folder, &["--exclude", "x/tests", "."]).len(), 3);
    let notice = "FAIL: 2 over the limit in 2 files. Excluded 2 by pattern.\n";
    assert!(run(&folder, &["--exclude", "tests"]).1.starts_with(notice));
}

#[test]
fn a_path_given_by_the_user_is_always_checked() {
    let folder = project("explicit", &["tests/t.gd", "tests/gen/g.gd"]);
    assert_eq!(files(&folder, &["tests", "--exclude", "tests"]).len(), 2);
    assert_eq!(
        files(&folder, &["tests/t.gd", "--exclude", "tests"]).len(),
        1
    );
    assert_eq!(
        files(&folder, &["tests", "--exclude", "tests/gen"]),
        ["tests/t.gd"]
    );
}

#[test]
fn invalid_patterns_are_errors() {
    let (code, output) = run(&project("invalid", &["a.gd"]), &["--exclude", "a[z-a]"]);
    assert_eq!(code, 2);
    assert!(
        output.contains("invalid exclude pattern `a[z-a]`"),
        "{output}"
    );
}
