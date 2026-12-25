//! `--explain`: where the points come from

mod common;

use std::fs;

use common::{error, function, project, run};
use serde_json::{Value, json};

const TRICKY: &str = "\
# A comment does not move the lines.
func f(a, b, c):
	if a and b or c:
		var g = func():
			for i in a:
				if b: pass
	match a:
		1 when b: f(1, 2, 3)
		2: pass
		_: pass
	return 1 if a else (2 if b else 3)
";

const EXPLAINED: &str = "\
src/a.gd:2 FAIL f: cognitive 15, cyclomatic 11, function-lines 10, parameters 3, nesting 4
  cognitive:
    3 +3 if, and, or
    5 +3 for (nested 2)
    6 +4 if (nested 3)
    7 +1 match
    8 +1 recursion
    11 +3 ternary, ternary (nested 1)
  cyclomatic: 2 if, 2 match arm, 2 ternary, 1 function, 1 or, 1 and, 1 for, 1 when
  nesting: 3 if > 4 lambda > 5 for > 6 if
";

const SHADER: &str = "\
shader_type spatial;
void fragment() {
	for (int i = 0; i < 3; i++)
		for (int j = 0; j < 3; j++) {
			if (a) { x = 1; }
			else if (b && c) { x = 2; }
			else { do { x = 3; } while (d); }
		}
	switch (q) { case 1: x = 1; break; default: break; }
}
";

const SHADER_EXPLAINED: &str = "
  cognitive:
    3 +1 for
    4 +2 for (nested 1)
    5 +3 if (nested 2)
    6 +2 else if, and
    7 +5 else, do (nested 3)
    9 +1 switch
  cyclomatic: 2 for, 1 function, 1 if, 1 else if, 1 and, 1 do, 1 case
  nesting: 3 for > 4 for > 7 else > 7 do
";

#[test]
fn every_point_has_its_line() {
    let folder = project("explain-lines", TRICKY);
    let (code, report) = run(&folder, &["--all", "--explain"]);
    assert_eq!(code, 1);
    assert!(report.contains(EXPLAINED), "{report}");
    fs::write(folder.join("src/a.gd"), TRICKY.replace('\n', "\r\n")).unwrap();
    assert_eq!(run(&folder, &["--all", "--explain"]).1, report);
}

#[test]
fn shaders_are_explained_too() {
    let folder = project("explain-shader", "");
    fs::write(folder.join("src/s.gdshader"), SHADER).unwrap();
    let report = run(&folder, &["--all", "--explain"]).1;
    assert!(report.contains(SHADER_EXPLAINED), "{report}");
}

#[test]
fn a_ternary_is_where_its_condition_is() {
    let folder = project(
        "explain-ternary",
        "func f(a):\n\tvar d = {\n\t\tx = 1,\n\t} if a else {}\n",
    );
    let shader = "void f() {\n\tx = a\n\t\t? 1 : 2;\n}\n";
    fs::write(folder.join("src/s.gdshader"), shader).unwrap();
    let report = run(&folder, &["--all", "--explain"]).1;
    assert!(report.contains("    4 +1 ternary\n"), "{report}");
    assert!(report.contains("    3 +1 ternary\n"), "{report}");
}

const ATTACK: &str = "\
func attack(targets):
	for target in targets:
		if target.alive and target.near:
			for shield in target.shields:
				if shield.up:
					if shield.broken or shield.old:
						shield.drop()
					else:
						return
";

const ATTACK_EXPLAINED: &str = "\
player.gd:1 attack: cognitive 18, nesting 5
  cognitive:
    2 +1 for
    3 +3 if (nested 1), and
    4 +3 for (nested 2)
    5 +4 if (nested 3)
    6 +6 if (nested 4), or
    8 +1 else
  nesting: 2 for > 3 if > 4 for > 5 if > 6 if
";

#[test]
fn the_documented_example_is_real() {
    let folder = project("explain-docs", ATTACK);
    let report = run(&folder, &["--explain"])
        .1
        .replace("src/a.gd", "player.gd");
    assert!(report.ends_with(ATTACK_EXPLAINED), "{report}");
    assert!(include_str!("../README.md").contains(ATTACK_EXPLAINED));
    let guide = include_str!("../src/guide.md").replace("\n    ", "\n");
    assert!(guide.contains(ATTACK_EXPLAINED));
}

#[test]
fn only_metrics_over_their_limit_are_explained() {
    let folder = project("explain-failed", &function("f", 2));
    let report = run(&folder, &["--explain"]).1;
    let (_, findings) = report.split_once("file-lines 500\n").unwrap();
    let expected = "src/a.gd:1 f: cognitive 2\n  cognitive:\n    2 +1 if\n    4 +1 if\n";
    assert_eq!(findings, expected);
}

#[test]
fn json_has_the_steps_only_if_asked() {
    let folder = project("explain-json", "func f(a):\n\tif a:\n\t\tif a: pass\n");
    let finding = |args: &[&str]| -> Value {
        let args = [args, &["--format", "jsonl"]].concat();
        let report = run(&folder, &args).1;
        serde_json::from_str(report.lines().nth(1).unwrap()).unwrap()
    };
    let steps = json!({"cognitive": [
        {"line": 2, "kind": "if", "cost": 1},
        {"line": 3, "kind": "if", "cost": 2, "nested": 1},
    ]});
    assert_eq!(finding(&["--explain"])["explain"], steps);
    assert_eq!(finding(&[]).get("explain"), None);
}

#[test]
fn fewer_findings_are_shown() {
    let source: String = (0..12).map(|i| function(&format!("f{i}"), 2)).collect();
    let folder = project("explain-limit", &source);
    let shown = |args: &[&str]| run(&folder, args).1.matches("src/a.gd:").count();
    assert_eq!(shown(&["--explain"]), 10);
    assert_eq!(shown(&["--explain", "--limit", "0"]), 12);
    assert_eq!(shown(&["--explain", "--all"]), 13);
}

#[test]
fn a_baseline_is_not_written_with_explanations() {
    let folder = project("explain-baseline", &function("f", 2));
    let message = error(&folder, &["--explain", "--write-baseline", "b.json"]);
    assert!(message.contains("cannot be used with"), "{message}");
    assert!(!folder.join("b.json").exists());
}
