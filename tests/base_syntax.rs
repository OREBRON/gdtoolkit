//! Old scores that may be wrong because the base version has a syntax error.

mod common;

use common::{
    function,
    git::{Repo, assert_nothing_changed},
};
use serde_json::{Value, json};

const BROKEN: &str = "func broken(a)\n\tif a:\n\t\tpass\n";
const WARNING: &str =
    "a.gd:8 WARNING: syntax of the base version not understood, old scores may be wrong\n";

/// The base has a mistake in line 8. `now` is what follows after its correction.
fn corrected(name: &str, now: &str) -> Repo {
    let before = function("bad", 3) + BROKEN;
    let repo = Repo::new(name, &[("a.gd", &before)]);
    repo.write("a.gd", &(function("broken", 1) + now));
    repo
}

fn syntax_errors(repo: &Repo) -> Value {
    let (_, output) = repo.check(&["--format", "json"]);
    let mut json: Value = serde_json::from_str(&output).unwrap();
    json["syntax_errors"].take()
}

#[test]
fn a_syntax_error_in_the_base_makes_the_result_incomplete() {
    let repo = corrected("base-syntax", &function("bad", 3));
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 0, "{output}");
    let verdict = "INCOMPLETE: 0 over the limit, 1 accepted by the base, in 1 changed files.";
    assert!(output.starts_with(verdict), "{output}");
    assert!(output.ends_with(&format!("\n{WARNING}")), "{output}");
}

#[test]
fn the_old_scores_are_used_in_spite_of_the_syntax_error() {
    let repo = corrected("base-syntax-worse", &function("bad", 4));
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 1, "{output}");
    assert!(
        output.starts_with("FAIL: 1 over the limit in 1 "),
        "{output}"
    );
    let end = format!("\n{WARNING}a.gd:4 bad: cognitive 4 (was 3)\n");
    assert!(output.ends_with(&end), "{output}");
}

#[test]
fn json_marks_a_syntax_error_in_the_base() {
    let repo = corrected("base-syntax-json", &function("bad", 3));
    let expected = json!([{"path": "a.gd", "line": 8, "in_base": true}]);
    assert_eq!(syntax_errors(&repo), expected);
    let (_, output) = repo.check(&["--format", "jsonl"]);
    let head: Value = serde_json::from_str(output.lines().next().unwrap()).unwrap();
    assert_eq!(
        (&head["passed"], &head["syntax_errors"]),
        (&json!(true), &expected)
    );
}

#[test]
fn a_file_never_has_two_warnings() {
    let repo = corrected("base-syntax-both", &function("bad", 3));
    repo.write("a.gd", &(function("bad", 2) + BROKEN));
    let (code, output) = repo.check(&[]);
    assert_eq!(code, 0, "{output}");
    let warning = "\na.gd:6 WARNING: syntax not understood, scores of this file may be wrong\n";
    assert!(output.ends_with(warning), "{output}");
    assert_eq!(output.matches(" WARNING: ").count(), 1, "{output}");
    assert_eq!(syntax_errors(&repo), json!([{"path": "a.gd", "line": 6}]));
}

#[test]
fn an_unchanged_or_new_file_has_no_warning_about_the_base() {
    let repo = Repo::new("base-syntax-same", &[("a.gd", BROKEN)]);
    assert_nothing_changed(repo.check(&[]));
    repo.write("b.gd", &function("good", 1));
    assert_eq!(syntax_errors(&repo), json!([]));
    repo.write("b.gd", BROKEN);
    assert_eq!(syntax_errors(&repo), json!([{"path": "b.gd", "line": 1}]));
}
