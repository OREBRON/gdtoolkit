//! `--base` fails only on what is new or worse than in the base.

mod common;

use common::{function, git::Repo};

const LIMITS: &str = "Limits: cognitive 1, cyclomatic 10, function-lines 50, parameters 5, \
                      nesting 4, file-lines 500\n";

/// Commits `before`, then checks `after` against it.
fn compare(name: &str, before: &str, after: &str, args: &[&str]) -> (i32, String) {
    let repo = Repo::new(name, &[("a.gd", before)]);
    repo.write("a.gd", after);
    repo.check(args)
}

/// The lines after the verdict and the limits
fn findings(output: &str) -> Vec<&str> {
    output.lines().skip(2).collect()
}

#[test]
fn worse_functions_fail() {
    let (before, after) = (function("bad", 3), function("bad", 4));
    let (code, output) = compare("base-worse", &before, &after, &[]);
    let verdict = "FAIL: 1 over the limit in 1 changed files.\n";
    let finding = "a.gd:1 bad: cognitive 4 (was 3)\n";
    assert_eq!((code, output), (1, [verdict, LIMITS, finding].concat()));
}

#[test]
fn functions_that_were_within_the_limit_show_their_old_score() {
    let before = function("one", 1) + "func zero(a):\n\tpass\n";
    let after = function("one", 2) + &function("zero", 2);
    let (code, output) = compare("base-crossed", &before, &after, &[]);
    assert_eq!(code, 1);
    let expected = [
        "a.gd:1 one: cognitive 2 (was 1)",
        "a.gd:6 zero: cognitive 2 (was 0)",
    ];
    assert_eq!(findings(&output), expected, "{output}");
}

#[test]
fn every_metric_that_got_worse_has_its_old_score() {
    let (before, after) = (function("bad", 3), function("bad", 4));
    let args = ["--max-cyclomatic", "2"];
    let (_, output) = compare("base-metrics", &before, &after, &args);
    let expected = ["a.gd:1 bad: cognitive 4 (was 3), cyclomatic 5 (was 4)"];
    assert_eq!(findings(&output), expected, "{output}");
}

#[test]
fn metrics_that_did_not_get_worse_are_not_listed() {
    let after = function("bad", 3).replace("(a)", "(a, b)");
    let args = ["--max-parameters", "1"];
    let (code, output) = compare("base-one-metric", &function("bad", 3), &after, &args);
    assert_eq!(code, 1);
    let expected = ["a.gd:1 bad: parameters 2 (was 1)"];
    assert_eq!(findings(&output), expected, "{output}");
}

#[test]
fn old_violations_are_accepted_even_when_they_move() {
    let after = function("good", 1) + &function("bad", 3);
    let (code, output) = compare("base-accepted", &function("bad", 3), &after, &[]);
    let verdict = "PASS: 0 over the limit, 1 accepted by the base, in 1 changed files.\n";
    assert_eq!((code, output), (0, [verdict, LIMITS].concat()));
}

#[test]
fn new_and_renamed_functions_fail() {
    let before = function("bad", 3) + &function("old", 3);
    let after = function("bad", 3) + &function("new", 2);
    let (code, output) = compare("base-new", &before, &after, &[]);
    assert_eq!(code, 1);
    let verdict = "FAIL: 1 over the limit, 1 accepted by the base, in 1 changed files.\n";
    assert!(output.starts_with(verdict), "{output}");
    assert_eq!(findings(&output), ["a.gd:8 new: cognitive 2"], "{output}");
}

#[test]
fn improved_functions_pass() {
    let before = function("bad", 4);
    let (code, output) = compare("base-better", &before, &function("bad", 3), &[]);
    let verdict = "PASS: 0 over the limit, 1 accepted by the base, in 1 changed files.\n";
    assert_eq!((code, output), (0, [verdict, LIMITS].concat()));
    let (code, output) = compare("base-fixed", &before, &function("bad", 1), &[]);
    let verdict = "PASS: 0 over the limit in 1 changed files.\n";
    assert_eq!((code, output), (0, [verdict, LIMITS].concat()));
}

#[test]
fn all_shows_the_old_score_of_every_metric_that_differs() {
    let before = function("better", 3) + &function("worse", 1);
    let after = function("better", 2) + &function("worse", 2) + &function("new", 1);
    let (_, output) = compare("base-all", &before, &after, &["--all"]);
    let better = "a.gd:1 ACCEPTED better: cognitive 2 (was 3), cyclomatic 3 (was 4), \
                  function-lines 5 (was 7), parameters 1, nesting 1";
    let worse = "a.gd:6 FAIL worse: cognitive 2 (was 1), cyclomatic 3 (was 2), \
                 function-lines 5 (was 3), parameters 1, nesting 1";
    let new =
        "a.gd:11 OK new: cognitive 1, cyclomatic 2, function-lines 3, parameters 1, nesting 1";
    let file = "a.gd:1 OK <file>: file-lines 13 (was 10)";
    let mut lines = findings(&output);
    lines.sort_unstable();
    let mut expected = [better, worse, new, file];
    expected.sort_unstable();
    assert_eq!(lines, expected, "{output}");
}

#[test]
fn file_length_is_compared() {
    let (before, after) = (function("f", 1), function("f", 1) + &function("g", 1));
    let args = ["--max-file-lines", "2"];
    let (code, output) = compare("base-length", &before, &after, &args);
    assert_eq!(code, 1);
    let expected = ["a.gd:1 <file>: file-lines 6 (was 3)"];
    assert_eq!(findings(&output), expected, "{output}");
}

#[test]
fn shaders_are_compared() {
    let shader = |code: &str| format!("void f() {{ {code} }}\n");
    let repo = Repo::new(
        "base-shader",
        &[("a.gdshader", &shader("if (a) { x = 1; }"))],
    );
    let worse = shader("if (a) { x = 1; } if (b) { x = 2; }");
    repo.write("a.gdshader", &worse);
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1);
    let expected = ["a.gdshader:1 f: cognitive 2 (was 1)"];
    assert_eq!(findings(&output), expected, "{output}");
}

#[test]
fn nothing_changed() {
    let broken = "func broken(a)\n\tif a:\n\t\tpass\n";
    let files = [("a.gd", &*function("bad", 3)), ("b.gd", broken)];
    let repo = Repo::new("base-nothing", &files);
    let expected = ["PASS: 0 over the limit in 0 changed files.\n", LIMITS].concat();
    assert_eq!(repo.check(&[]), (0, expected.clone()));
    assert_eq!(repo.check(&["--all"]), (0, expected));
}

#[test]
fn changed_files_that_were_not_fully_measured_are_incomplete() {
    let after = function("bad", 3) + "func broken(a)\n\tif a:\n\t\tpass\n";
    let (code, output) = compare("base-incomplete", &function("bad", 3), &after, &[]);
    assert_eq!(code, 0);
    let verdict = "INCOMPLETE: 0 over the limit, 1 accepted by the base, in 1 changed files. \
                   1 not fully measured, see WARNING.\n";
    assert!(output.starts_with(verdict), "{output}");
    assert!(output.contains("\na.gd:8 WARNING: "), "{output}");
}

#[test]
fn limit_excludes_and_addons_work_as_without_a_base() {
    let repo = Repo::new("base-options", &[("a.gd", "")]);
    let bad = function("bad", 3) + &function("worse", 4);
    for file in ["a.gd", "addons/b.gd", "gen/c.gd", "tests/d.gd"] {
        repo.write(file, &bad);
    }
    repo.write("gdtoolkit.toml", "exclude = [\"gen\"]\n");
    let (code, output) = repo.check(&["--limit", "1", "--exclude", "tests"]);
    assert_eq!(code, 1);
    let verdict = "FAIL: 2 over the limit in 1 changed files. \
                   Skipped 1 in addons/; use --include-addons. Excluded 2 by pattern. \
                   Showing the 1 worst; use --limit 0 for all, or pass a path.\n";
    assert!(output.starts_with(verdict), "{output}");
    assert_eq!(findings(&output), ["a.gd:8 worse: cognitive 4"], "{output}");
}
