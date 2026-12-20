use std::{
    fs,
    process::{Command, Output},
};

const SHADER: &str = "void f() { if (a) { x = 1; } }\n";

/// Runs the binary on a project holding one script and one shader, each scoring 1.
fn run(name: &str, args: &[&str], env: &[(&str, &str)]) -> (i32, String) {
    let project = std::path::Path::new(env!("CARGO_TARGET_TMPDIR")).join(name);
    fs::create_dir_all(&project).unwrap();
    fs::write(project.join("a.gd"), "func f(a):\n\tif a:\n\t\tpass\n").unwrap();
    fs::write(project.join("b.gdshaderinc"), SHADER).unwrap();
    let Output {
        status,
        stdout,
        stderr,
    } = Command::new(env!("CARGO_BIN_EXE_gdtoolkit"))
        .arg(&project)
        .args(args)
        .envs(env.iter().copied())
        .output()
        .unwrap();
    (
        status.code().unwrap(),
        String::from_utf8([stdout, stderr].concat()).unwrap(),
    )
}

#[test]
fn defaults_are_15_and_10() {
    let (code, output) = run("defaults", &["--all"], &[]);
    assert_eq!(code, 0, "{output}");
    assert!(output.contains("Limits: cognitive 15, cyclomatic 10, "));
    assert_eq!(
        output.matches("OK f: cognitive 1, cyclomatic 2, ").count(),
        2,
        "{output}"
    );
}

#[test]
fn flags_set_the_threshold_and_disable_shaders() {
    let env = [
        ("GDTOOLKIT_COGNITIVE_THRESHOLD", "0"),
        ("GDTOOLKIT_SHADER_ANALYSIS", "false"),
    ];
    let (code, output) = run("flags", &[], &env);
    assert_eq!(code, 1);
    assert!(
        output.starts_with(
            "FAIL: 1 over the limit in 1 files.\nLimits: cognitive 0, cyclomatic 10, "
        ),
        "{output}"
    );
}

#[test]
fn failures_list_only_the_exceeded_metrics() {
    let (_, output) = run("exceeded", &["--max-cognitive", "0"], &[]);
    assert!(output.contains("a.gd:1 f: cognitive 1\n"), "{output}");
}

#[test]
fn json_carries_the_same_findings() {
    let args = [
        "--format",
        "json",
        "--max-cognitive",
        "0",
        "--max-nesting",
        "7",
    ];
    let (code, output) = run("json", &args, &[("GDTOOLKIT_SHADER_ANALYSIS", "false")]);
    let json: serde_json::Value = serde_json::from_str(&output).unwrap();
    assert_eq!((code, &json["passed"]), (1, &false.into()));
    let summary = serde_json::json!({"files": 1, "functions": 1, "failed": 1, "accepted": 0, "shown": 1, "hidden": 0, "skipped_addons": 0, "excluded": 0});
    assert_eq!(json["summary"], summary);
    assert_eq!(json["limits"]["nesting"], 7);
    let finding = &json["findings"][0];
    assert!(finding["path"].as_str().unwrap().ends_with("a.gd"));
    assert_eq!(
        (&finding["line"], &finding["name"]),
        (&1.into(), &"f".into())
    );
    assert_eq!(finding["cognitive"], 1);
    assert_eq!(finding.as_object().unwrap().len(), 4, "{finding}");
}

#[test]
fn jsonl_holds_the_same_data_as_json() {
    let parse = |text: &str| -> serde_json::Value { serde_json::from_str(text).unwrap() };
    let args = |format| ["--max-cognitive", "0", "--format", format];
    let mut json = parse(&run("jsonl", &args("json"), &[]).1);
    let (code, output) = run("jsonl", &args("jsonl"), &[]);
    let mut lines = output.lines().map(parse);
    let head = lines.next().unwrap();
    let findings = json.as_object_mut().unwrap().remove("findings").unwrap();
    assert_eq!((code, head), (1, json));
    assert_eq!(lines.collect::<Vec<_>>(), *findings.as_array().unwrap());
    assert_eq!(findings.as_array().unwrap().len(), 2);
}

#[test]
fn json_lists_every_score_with_all() {
    let (_, output) = run("json-all", &["--format", "json", "--all"], &[]);
    let json: serde_json::Value = serde_json::from_str(&output).unwrap();
    let is_f = |finding: &&serde_json::Value| finding["name"] == "f";
    let finding = json["findings"].as_array().unwrap().iter().find(is_f);
    let finding = finding.unwrap();
    assert_eq!(
        (&finding["status"], &finding["nesting"]),
        (&"ok".into(), &1.into())
    );
}

#[test]
fn version_names_the_company_and_author() {
    let (code, output) = run("version", &["--version"], &[]);
    let expected = "gdtoolkit 0.1.0\nCompany: OREBRON\nAuthor: Ozan Yıldız\n";
    assert_eq!((code, output.as_str()), (0, expected));
}

#[test]
fn arguments_beat_flags() {
    let env = [("GDTOOLKIT_COGNITIVE_THRESHOLD", "0")];
    assert_eq!(run("arguments", &["--max-cognitive", "1"], &env).0, 0);
}

#[test]
fn malformed_flag_is_an_error() {
    let (code, output) = run(
        "malformed",
        &[],
        &[("GDTOOLKIT_COGNITIVE_THRESHOLD", "many")],
    );
    assert_eq!(code, 2);
    assert!(output.contains("cognitive-threshold"), "{output}");
}
