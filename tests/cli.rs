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
    assert_eq!(
        output
            .matches("OK f: cognitive 1 (limit 15), cyclomatic 2 (limit 10), ")
            .count(),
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
        output.ends_with(
            "RESULT: FAIL: 1 over the limit, 0 accepted by the baseline, 1 functions in 1 files\n"
        ),
        "{output}"
    );
}

#[test]
fn failures_list_only_the_exceeded_metrics() {
    let (_, output) = run("exceeded", &["--max-cognitive", "0"], &[]);
    assert!(
        output.contains("FAIL f: cognitive 1 (limit 0)\n"),
        "{output}"
    );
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
