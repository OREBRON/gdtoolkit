use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
};

/// A function with cognitive complexity 1 per `if`.
fn function(name: &str, ifs: usize) -> String {
    format!("func {name}(a):\n{}", "\tif a:\n\t\tpass\n".repeat(ifs))
}

fn project(name: &str, source: &str) -> PathBuf {
    let folder = Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(folder.join("src")).unwrap();
    fs::write(folder.join("src/a.gd"), source).unwrap();
    folder
}

/// Runs the binary inside `folder` with a cognitive limit of 1.
fn run(folder: &Path, args: &[&str]) -> (i32, String) {
    let output = Command::new(env!("CARGO_BIN_EXE_godot-toolkit"))
        .current_dir(folder)
        .args(["--max-cognitive", "1"])
        .args(args)
        .output()
        .unwrap();
    let text = [output.stdout, output.stderr].concat();
    (
        output.status.code().unwrap(),
        String::from_utf8(text).unwrap(),
    )
}

#[test]
fn records_only_violations() {
    let folder = project("records", &(function("bad", 3) + &function("good", 1)));
    let (code, output) = run(&folder, &["--write-baseline", "known.json"]);
    assert_eq!(
        (code, output.as_str()),
        (0, "1 functions recorded in known.json\n")
    );
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(folder.join("known.json")).unwrap()).unwrap();
    let expected = serde_json::json!({"src/a.gd": {"bad": {"cognitive": 3, "cyclomatic": 4}}});
    assert_eq!(json, expected);
}

#[test]
fn files_outside_the_baseline_folder_are_rejected() {
    let folder = project("outside", &function("bad", 3));
    fs::create_dir_all(folder.join("ci")).unwrap();
    let (code, output) = run(&folder, &["src", "--write-baseline", "ci/known.json"]);
    assert_eq!(code, 2);
    assert!(output.contains("outside the baseline folder"), "{output}");
}
