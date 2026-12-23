//! What `hook run` tells the agent about code that is new or worse.

mod common;

use std::path::MAIN_SEPARATOR;

use common::{function, hook::Game};

/// Also the example in the README
const REASON: &str = "\
gdtoolkit: 2 functions or files are over a limit and new or worse than before this turn.
Limits: cognitive 15, cyclomatic 10, function-lines 50, parameters 5, nesting 4, file-lines 500
player.gd:36 _process: cognitive 19 (was 12), nesting 5 (was 3)
player.gd:80 dash: cyclomatic 12
If you wrote this, simplify it now without changing what it does; `gdtoolkit --help-llm` explains \
how. If that would make the code worse, or the change is not yours, leave it and tell the user. \
This is reported only once.";

/// One `if` inside the other, then more of them side by side
fn process(depth: usize, flat: usize) -> String {
    let nested: String = (1..=depth)
        .map(|level| "\t".repeat(level) + "if a:\n")
        .collect();
    let inner = "\t".repeat(depth + 1) + "pass\n";
    let flat = "\tif a:\n\t\tpass\n".repeat(flat);
    ["func _process(a):\n", &nested, &inner, &flat].concat()
}

/// Adds `code` so that it starts at `line`.
fn put(file: &mut String, line: usize, code: &str) {
    let blank = line - 1 - file.lines().count();
    *file += &("\n".repeat(blank) + code);
}

/// A function that is over the limit from six parameters on
fn parameters(count: usize) -> String {
    let names: Vec<_> = (0..count).map(|i| format!("p{i}")).collect();
    format!("func f{count}({}):\n\tpass\n", names.join(", "))
}

#[test]
fn the_reason_has_findings_and_instructions() {
    let (mut before, mut after) = (String::new(), String::new());
    put(&mut before, 36, &process(3, 6));
    put(&mut after, 36, &process(5, 4));
    put(&mut after, 80, &function("dash", 11));
    let game = Game::new("report-reason", &[("player.gd", &before)]);
    game.start();
    game.write("player.gd", &after);
    let reason = game.stop().unwrap();
    assert_eq!(reason.trim_end(), REASON);
    assert!(include_str!("../README.md").contains(REASON));
}

#[test]
fn one_finding_has_its_own_wording() {
    let game = Game::new("report-one", &[]);
    game.start();
    game.write("player.gd", &function("dash", 11));
    let reason = game.stop().unwrap();
    let first = "gdtoolkit: 1 function or file is over a limit and new or worse than before this \
                 turn.";
    assert_eq!(reason.lines().next(), Some(first));
    let (_, guide) = game.call(&["--help-llm"]);
    assert!(guide.contains(first), "agents have to recognize it");
}

#[test]
fn paths_have_the_separator_of_the_system() {
    let game = Game::new("report-path", &[]);
    game.start();
    game.write("scripts/enemy.gd", &function("dash", 11));
    let reason = game.stop().unwrap();
    let finding = format!("scripts{MAIN_SEPARATOR}enemy.gd:1 dash: cyclomatic 12");
    assert_eq!(reason.lines().nth(2), Some(&*finding), "{reason}");
}

#[test]
fn files_and_shaders_are_checked() {
    let shader = |ifs| format!("void f() {{ {} }}\n", "if (a) { x = 1; } ".repeat(ifs));
    let long = |lines| "var a = 1\n".repeat(lines);
    let files = [("long.gd", &*long(500)), ("a.gdshader", &shader(1))];
    let game = Game::new("report-kinds", &files);
    game.start();
    game.write("long.gd", &long(501));
    game.write("a.gdshader", &shader(11));
    let expected = [
        "a.gdshader:1 f: cyclomatic 12 (was 2)",
        "long.gd:1 <file>: file-lines 501 (was 500)",
    ];
    assert_eq!(game.findings(), expected);
}

#[test]
fn metrics_that_did_not_get_worse_are_not_listed() {
    let before = function("dash", 11).replace("(a)", "(a, b, c, d, e, f)");
    let after = function("dash", 12).replace("(a)", "(a, b, c, d, e, f)");
    let game = Game::new("report-metric", &[("player.gd", &before)]);
    game.start();
    game.write("player.gd", &after);
    let expected = ["player.gd:1 dash: cyclomatic 13 (was 12)"];
    assert_eq!(game.findings(), expected);
}

#[test]
fn the_20_worst_are_listed() {
    let game = Game::new("report-many", &[]);
    game.start();
    game.write("many.gd", &(6..=30).map(parameters).collect::<String>());
    let reason = game.stop().unwrap();
    let lines: Vec<_> = reason.lines().collect();
    let first = "gdtoolkit: 25 functions or files are over a limit and new or worse";
    assert!(lines[0].starts_with(first), "{reason}");
    let line = |count: usize| {
        let line = 1 + 2 * (count - 6);
        format!("many.gd:{line} f{count}: parameters {count}")
    };
    let worst: Vec<_> = (11..=30).rev().map(line).collect();
    assert_eq!(lines[2..22], worst, "{reason}");
    assert_eq!(lines[22], "5 more are not shown.", "{reason}");
    assert!(lines[23].starts_with("If you wrote this, "), "{reason}");
}

#[test]
fn up_to_20_findings_are_complete() {
    let game = Game::new("report-20", &[]);
    game.start();
    game.write("many.gd", &(6..=25).map(parameters).collect::<String>());
    let reason = game.stop().unwrap();
    assert_eq!(common::hook::findings(&reason).len(), 20);
    assert!(!reason.contains("not shown"), "{reason}");
}
