//! Writing over an existing baseline can only make it stricter.

mod common;

use std::{fs, path::Path};

use common::{edit, function, project, run};
use serde_json::{Value, json};

const WRITE: [&str; 2] = ["--write-baseline", "known.json"];

fn recorded(folder: &Path) -> Value {
    serde_json::from_str(&fs::read_to_string(folder.join("known.json")).unwrap()).unwrap()
}

/// Records `before`, then writes the baseline again for `after`.
fn rewrite(name: &str, before: &str, after: &str) -> (i32, String, Value) {
    let folder = project(name, before);
    assert_eq!(run(&folder, &WRITE).0, 0);
    edit(&folder, after);
    let (code, output) = run(&folder, &WRITE);
    (code, output, recorded(&folder)["src/a.gd"].clone())
}

#[test]
fn lower_scores_are_recorded() {
    let (code, _, known) = rewrite("lower", &function("bad", 5), &function("bad", 3));
    assert_eq!(code, 0);
    assert_eq!(known["bad"]["cognitive"], 3);
}

#[test]
fn higher_scores_are_refused() {
    let (code, output, known) = rewrite("higher", &function("bad", 3), &function("bad", 5));
    assert_eq!(code, 1);
    assert_eq!(
        output,
        "1 violations recorded in known.json\n\
         1 new or worse, not added; use --baseline known.json to list them\n"
    );
    assert_eq!(known["bad"]["cognitive"], 3);
}

#[test]
fn each_metric_is_kept_at_its_lowest() {
    let nested = "func bad(a):\n\tif a:\n\t\tif a:\n\t\t\tif a:\n\t\t\t\tpass\n";
    let (code, _, known) = rewrite("metrics", &function("bad", 7), nested);
    assert_eq!(code, 0, "nesting is within its normal limit");
    assert_eq!(known["bad"]["cognitive"], 6);
    assert_eq!(known["bad"]["nesting"], 1);
}

#[test]
fn new_violations_are_refused() {
    let after = function("bad", 3) + &function("new", 2);
    let (code, _, known) = rewrite("refused", &function("bad", 3), &after);
    assert_eq!(code, 1);
    assert!(known.get("bad").is_some() && known.get("new").is_none());
}

#[test]
fn fixed_functions_cannot_come_back() {
    let folder = project("fixed", &function("bad", 3));
    assert_eq!(run(&folder, &WRITE).0, 0);
    edit(&folder, &function("bad", 1));
    assert_eq!(run(&folder, &WRITE).0, 0);
    assert_eq!(recorded(&folder), json!({}));
    edit(&folder, &function("bad", 3));
    assert_eq!(run(&folder, &WRITE).0, 1);
    assert_eq!(recorded(&folder), json!({}));
}

#[test]
fn only_deleted_files_are_dropped_without_being_checked() {
    let folder = project("unchecked", &function("bad", 3));
    for name in ["kept", "deleted"] {
        fs::write(folder.join(format!("src/{name}.gd")), function("bad", 3)).unwrap();
    }
    assert_eq!(run(&folder, &WRITE).0, 0);
    fs::remove_file(folder.join("src/deleted.gd")).unwrap();
    assert_eq!(run(&folder, &[&["src/a.gd"], &WRITE[..]].concat()).0, 0);
    let known = recorded(&folder);
    let files: Vec<_> = known.as_object().unwrap().keys().collect();
    assert_eq!(files, ["src/a.gd", "src/kept.gd"]);
}

#[test]
fn files_with_syntax_errors_keep_their_records() {
    let (_, _, known) = rewrite("syntax", &function("bad", 3), "func bad(:\n\tif if\n");
    assert_eq!(known["bad"]["cognitive"], 3);
}

#[test]
fn broken_baselines_are_not_overwritten() {
    let folder = project("unreadable", &function("bad", 3));
    fs::write(folder.join("known.json"), "{").unwrap();
    assert_eq!(run(&folder, &WRITE).0, 2);
    assert_eq!(fs::read_to_string(folder.join("known.json")).unwrap(), "{");
}
