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
    let output = Command::new(env!("CARGO_BIN_EXE_gdtoolkit"))
        .current_dir(folder)
        .args(["--max-cognitive", "1"])
        .args(args)
        .output()
        .unwrap();
    let text = [output.stdout, output.stderr].concat();
    (
        output.status.code().unwrap(),
        String::from_utf8(text).unwrap().replace('\\', "/"),
    )
}

#[test]
fn records_only_violations() {
    let folder = project("records", &(function("bad", 3) + &function("good", 1)));
    let (code, output) = run(&folder, &["--write-baseline", "known.json"]);
    assert_eq!(
        (code, output.as_str()),
        (0, "1 violations recorded in known.json\n")
    );
    let json: serde_json::Value =
        serde_json::from_str(&fs::read_to_string(folder.join("known.json")).unwrap()).unwrap();
    let recorded = json["src/a.gd"].as_object().unwrap();
    assert_eq!(recorded.keys().collect::<Vec<_>>(), ["bad"]);
    assert_eq!(recorded["bad"]["cognitive"], 3);
}

#[test]
fn files_outside_the_baseline_folder_are_rejected() {
    let folder = project("outside", &function("bad", 3));
    fs::create_dir_all(folder.join("ci")).unwrap();
    let (code, output) = run(&folder, &["src", "--write-baseline", "ci/known.json"]);
    assert_eq!(code, 2);
    assert!(output.contains("outside the baseline folder"), "{output}");
}

/// Records `before`, then checks `after` against it.
fn compare(name: &str, before: &str, after: &str) -> (i32, String) {
    let folder = project(name, before);
    assert_eq!(run(&folder, &["--write-baseline", "known.json"]).0, 0);
    project(name, after);
    run(&folder, &["--baseline", "known.json"])
}

#[test]
fn unchanged_violations_pass_even_when_they_move() {
    let after = function("good", 1) + &function("bad", 3);
    let (code, output) = compare("unchanged", &function("bad", 3), &after);
    let summary = "PASS: 0 over the limit, 1 accepted by the baseline, in 1 files.\n";
    assert_eq!(code, 0);
    assert!(output.starts_with(summary), "{output}");
}

#[test]
fn worse_functions_fail() {
    let (code, output) = compare("worse", &function("bad", 3), &function("bad", 4));
    assert_eq!(code, 1);
    assert!(
        output.contains("a.gd:1 bad: cognitive 4 (baseline 3)"),
        "{output}"
    );
}

#[test]
fn json_names_the_raised_limit() {
    let folder = project("raised", &function("bad", 3));
    assert_eq!(run(&folder, &["--write-baseline", "known.json"]).0, 0);
    project("raised", &function("bad", 4));
    let (_, output) = run(&folder, &["--baseline", "known.json", "--format", "json"]);
    let json: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!(json["findings"][0]["cognitive"], 4);
    assert_eq!(json["findings"][0]["baseline"]["cognitive"], 3);
}

#[test]
fn the_worst_findings_come_first() {
    let source = function("bad", 2) + &function("worst", 9) + &function("worse", 4);
    let (_, output) = run(&project("ranked", &source), &[]);
    let names: Vec<_> = output
        .lines()
        .skip(2)
        .map(|line| line.split([' ', ':']).nth(2).unwrap())
        .collect();
    assert_eq!(names, ["worst", "worse", "bad"]);
}

#[test]
fn only_the_worst_50_are_shown() {
    let source: String = (0..60).map(|i| function(&format!("f{i}"), 2)).collect();
    let folder = project("limited", &source);
    let shown = |args: &[&str]| run(&folder, args).1.lines().count() - 2;
    let (code, output) = run(&folder, &[]);
    assert_eq!(code, 1);
    let notice = "FAIL: 60 over the limit in 1 files. Showing the 50 worst; use --limit 0 for all";
    assert!(output.starts_with(notice), "{output}");
    assert_eq!(shown(&[]), 50);
    assert_eq!(shown(&["--limit", "3"]), 3);
    assert_eq!(shown(&["--limit", "0"]), 60);
    assert_eq!(shown(&["--all"]), 61, "every function and the file");
    assert_eq!(run(&folder, &["--limit", "1"]).0, 1);
}

#[test]
fn addons_are_skipped_unless_asked_for() {
    let folder = project("addons", &function("good", 1));
    fs::create_dir_all(folder.join("addons/x")).unwrap();
    fs::write(folder.join("addons/x/b.gd"), function("bad", 3)).unwrap();
    let (code, output) = run(&folder, &[]);
    assert_eq!(code, 0);
    let notice = "PASS: 0 over the limit in 1 files. Skipped 1 in addons/; use --include-addons.\n";
    assert!(output.starts_with(notice), "{output}");
    assert_eq!(run(&folder, &["--include-addons"]).0, 1);
    assert_eq!(run(&folder, &["addons/x"]).0, 1);
    assert_eq!(run(&folder, &["addons/x/b.gd"]).0, 1);
}

#[test]
fn new_violations_fail() {
    let after = function("bad", 3) + &function("new", 2);
    let (code, output) = compare("new", &function("bad", 3), &after);
    assert_eq!(code, 1);
    assert!(output.contains(" new: cognitive 2\n"), "{output}");
    assert!(!output.contains(" bad:"), "{output}");
}

#[test]
fn improved_functions_pass() {
    assert_eq!(
        compare("improved", &function("bad", 3), &function("bad", 2)).0,
        0
    );
}

#[test]
fn the_working_directory_does_not_matter() {
    let folder = project("directory", &function("bad", 3));
    assert_eq!(run(&folder, &["--write-baseline", "known.json"]).0, 0);
    let (code, output) = run(
        &folder.join("src"),
        &["a.gd", "--baseline", "../known.json"],
    );
    assert_eq!(code, 0, "{output}");
}

#[test]
fn missing_or_broken_baselines_are_errors() {
    let folder = project("broken", &function("bad", 3));
    fs::write(folder.join("broken.json"), "{").unwrap();
    assert_eq!(run(&folder, &["--baseline", "missing.json"]).0, 2);
    assert_eq!(run(&folder, &["--baseline", "broken.json"]).0, 2);
}

#[test]
fn file_length_is_covered() {
    let folder = project("length", &function("f", 1));
    let limit = ["--max-file-lines", "2"];
    let (code, output) = run(&folder, &limit);
    assert_eq!(code, 1);
    assert!(
        output.contains("\nsrc/a.gd:1 <file>: file-lines 3\n"),
        "{output}"
    );
    let write = [&limit[..], &["--write-baseline", "known.json"]].concat();
    assert_eq!(run(&folder, &write).0, 0);
    let known = [&limit[..], &["--baseline", "known.json"]].concat();
    assert_eq!(run(&folder, &known).0, 0);
    project("length", &function("f", 2));
    assert_eq!(run(&folder, &known).0, 1);
}
