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
    run_with(folder, args, &[])
}

fn run_with(folder: &Path, args: &[&str], env: &[(&str, &str)]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_gdtoolkit"))
        .current_dir(folder)
        .args(args)
        .envs(env.iter().copied())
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

fn configure(folder: &Path, text: &str) {
    fs::write(folder.join("gdtoolkit.toml"), text).unwrap();
}

#[test]
fn config_excludes_relative_to_its_folder() {
    let folder = project("config", &["a.gd", "tests/t.gd", "x/a.gd", "x/tests/t.gd"]);
    configure(&folder, "exclude = [\"/tests\", \"x/a.gd\"]\n");
    assert_eq!(files(&folder, &[]), ["a.gd", "x/tests/t.gd"]);
    assert_eq!(
        files(&folder.join("x"), &[]),
        ["tests/t.gd"],
        "found from a subfolder"
    );
    let from_outside = files(folder.parent().unwrap(), &["config"]);
    assert_eq!(from_outside, ["config/a.gd", "config/x/tests/t.gd"]);
    assert_eq!(
        files(&folder, &["--exclude", "x"]),
        ["a.gd"],
        "both sources apply"
    );
}

#[test]
fn config_can_include_addons() {
    let folder = project("config-addons", &["addons/a.gd"]);
    assert_eq!(files(&folder, &[]).len(), 0);
    configure(&folder, "include-addons = true\n");
    assert_eq!(files(&folder, &[]).len(), 1);
}

#[test]
fn limits_come_from_arguments_then_flags_then_config() {
    let folder = project("config-limits", &["a.gd"]);
    configure(&folder, "[limits]\nparameters = 9\nfile-lines = 7\n");
    let limits = |args: &[&str], env: &[(&str, &str)]| run_with(&folder, args, env).1;
    let flag = [("GDTOOLKIT_PARAMETERS_THRESHOLD", "8")];
    assert!(limits(&[], &[]).contains(
        "cognitive 15, cyclomatic 10, function-lines 50, parameters 9, nesting 4, file-lines 7\n"
    ));
    assert!(limits(&[], &flag).contains("parameters 8,"));
    assert!(limits(&["--max-parameters", "7"], &flag).contains("parameters 7,"));
}

#[test]
fn mistakes_in_the_config_are_errors() {
    let folder = project("config-broken", &["a.gd"]);
    for text in [
        "exclud = []",
        "[limits]\ncognitiv = 3",
        "[limits]\nnesting = -1",
        "exclude = \"tests\"",
    ] {
        configure(&folder, text);
        let (code, output) = run(&folder, &[]);
        assert_eq!(code, 2, "{text}");
        assert!(output.contains("gdtoolkit.toml"), "{output}");
    }
}

#[test]
fn gitignore_applies_outside_git_repositories() {
    let folder = std::env::temp_dir().join(format!("gdtoolkit-ignore-{}", std::process::id()));
    fs::create_dir_all(folder.join("build")).unwrap();
    fs::write(folder.join(".gitignore"), "build/\n").unwrap();
    fs::write(folder.join("a.gd"), BAD).unwrap();
    fs::write(folder.join("build/b.gd"), BAD).unwrap();
    let found = files(&folder, &[]);
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(found, ["a.gd"]);
}

/// For example, a home folder in git often ignores everything, and worktrees can be in a folder
/// that the main checkout ignores.
#[test]
fn gitignore_above_the_repository_does_not_matter() {
    let folder = std::env::temp_dir().join(format!("gdtoolkit-above-{}", std::process::id()));
    fs::create_dir_all(folder.join("game/.git")).unwrap();
    fs::create_dir_all(folder.join("game/scripts")).unwrap();
    fs::write(folder.join(".gitignore"), "*\n").unwrap();
    fs::write(folder.join("game/.gitignore"), "b.gd\n").unwrap();
    for file in ["a.gd", "b.gd", "scripts/a.gd", "scripts/b.gd"] {
        fs::write(folder.join("game").join(file), BAD).unwrap();
    }
    let all = files(&folder.join("game"), &[]);
    let below = files(&folder.join("game/scripts"), &[]);
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(all, ["a.gd", "scripts/a.gd"]);
    assert_eq!(below, ["a.gd"]);
}

#[test]
fn gitignore_applies_to_repositories_inside_the_project() {
    let folder = std::env::temp_dir().join(format!("gdtoolkit-inside-{}", std::process::id()));
    fs::create_dir_all(folder.join(".git")).unwrap();
    fs::create_dir_all(folder.join("vendor/lib/.git")).unwrap();
    fs::write(folder.join(".gitignore"), "vendor/lib/*\n").unwrap();
    fs::write(folder.join("a.gd"), BAD).unwrap();
    fs::write(folder.join("vendor/lib/b.gd"), BAD).unwrap();
    let found = files(&folder, &[]);
    fs::remove_dir_all(&folder).unwrap();
    assert_eq!(found, ["a.gd"]);
}
