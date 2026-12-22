//! The fields that `--base` adds to JSON and JSONL, and that nothing else changes.

mod common;

use common::{function, git::Repo, run};
use serde_json::{Value, json};

/// One file for each case: worse, new, unchanged and moved
fn repo(name: &str) -> Repo {
    let before = function("bad", 3) + &function("old", 3);
    let moved = function("moved", 3);
    let files = [("a.gd", &*before), ("b.gd", &before), ("c.gd", &moved)];
    let repo = Repo::new(name, &files);
    repo.write("a.gd", &(function("bad", 4) + &function("old", 3)));
    repo.write("new.gd", &function("new", 2));
    repo.rename("c.gd", "d.gd");
    repo
}

fn parse(text: &str) -> Value {
    serde_json::from_str(text).unwrap()
}

#[test]
fn json_has_the_old_scores_and_the_unchanged_files() {
    let (code, output) = repo("base-json").check(&["--format", "json"]);
    assert_eq!(code, 1);
    let json = parse(&output);
    let summary = json!({"files": 2, "functions": 3, "failed": 2, "accepted": 1, "shown": 2,
        "hidden": 0, "skipped_addons": 0, "excluded": 0, "unchanged": 2});
    assert_eq!(json["summary"], summary);
    let findings = json!([
        {"path": "a.gd", "line": 1, "name": "bad", "cognitive": 4, "base": {"cognitive": 3}},
        {"path": "new.gd", "line": 1, "name": "new", "cognitive": 2},
    ]);
    assert_eq!(json["findings"], findings);
}

#[test]
fn jsonl_has_the_same_fields() {
    let repo = repo("base-jsonl");
    let mut json = parse(&repo.check(&["--format", "json"]).1);
    let (code, output) = repo.check(&["--format", "jsonl"]);
    assert_eq!(code, 1);
    let mut lines = output.lines().map(parse);
    let head = lines.next().unwrap();
    assert_eq!(head["summary"]["unchanged"], 2);
    let findings = json.as_object_mut().unwrap().remove("findings").unwrap();
    assert_eq!(head, json);
    assert_eq!(lines.collect::<Vec<_>>(), *findings.as_array().unwrap());
}

#[test]
fn all_lists_the_same_old_scores_as_the_text() {
    let (_, output) = repo("base-json-all").check(&["--all", "--format", "json"]);
    let json = parse(&output);
    let findings = json["findings"].as_array().unwrap();
    let base = |name: &str| {
        let finding = findings.iter().find(|finding| finding["name"] == name);
        finding.unwrap().get("base")
    };
    let worse = json!({"cognitive": 3, "cyclomatic": 4, "function-lines": 7});
    assert_eq!(base("bad"), Some(&worse));
    assert_eq!(base("<file>"), Some(&json!({"file-lines": 14})));
    assert_eq!((base("old"), base("new")), (None, None));
    let has_baseline = |finding: &Value| finding.get("baseline").is_some();
    assert!(!findings.iter().any(has_baseline), "{json}");
}

#[test]
fn unchanged_is_there_even_when_it_is_zero() {
    let repo = Repo::new("base-json-zero", &[("a.gd", "")]);
    repo.write("a.gd", &function("good", 1));
    let (code, output) = repo.check(&["--format", "json"]);
    assert_eq!(code, 0);
    assert_eq!(parse(&output)["summary"]["unchanged"], 0);
}

#[test]
fn without_a_base_the_output_stays_as_it_was() {
    let repo = repo("base-json-without");
    let output = |args: &[&str]| run(&repo.folder, args).1;
    let text = "FAIL: 6 over the limit in 4 files.\n\
        Limits: cognitive 1, cyclomatic 10, function-lines 50, parameters 5, nesting 4, \
        file-lines 500\n\
        a.gd:1 bad: cognitive 4\na.gd:10 old: cognitive 3\nb.gd:1 bad: cognitive 3\n\
        b.gd:8 old: cognitive 3\nd.gd:1 moved: cognitive 3\nnew.gd:1 new: cognitive 2\n";
    assert_eq!(output(&[]), text);
    let jsonl = r#"{"passed":false,"summary":{"files":4,"functions":6,"failed":6,"accepted":0,"shown":1,"hidden":5,"skipped_addons":0,"excluded":0},"limits":{"cognitive":1,"cyclomatic":10,"function-lines":50,"parameters":5,"nesting":4,"file-lines":500},"syntax_errors":[]}
{"path":"a.gd","line":1,"name":"bad","cognitive":4}
"#;
    assert_eq!(output(&["--limit", "1", "--format", "jsonl"]), jsonl);
    let write = ["--write-baseline", "known.json", "b.gd", "d.gd"];
    assert_eq!(output(&write), "3 violations recorded in known.json\n");
    repo.write("d.gd", &function("moved", 4));
    let known = ["--baseline", "known.json", "d.gd"];
    assert!(output(&known).ends_with("d.gd:1 moved: cognitive 4 (baseline 3)\n"));
}
