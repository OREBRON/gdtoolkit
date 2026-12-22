//! Code that could not be read must not be taken for simple code.

mod common;

use common::{function, project, run};

const NESTED: &str = "\tif a:\n\t\tif a:\n\t\t\tif a:\n\t\t\t\tpass\n";

#[test]
fn a_function_without_its_colon_is_reported() {
    let folder = project("syntax-colon", &format!("func bad(a)\n{NESTED}"));
    let (code, output) = run(&folder, &[]);
    assert_eq!(code, 0, "no limit is exceeded in what was measured");
    let verdict = "INCOMPLETE: 0 over the limit in 1 files. 1 not fully measured, see WARNING.\n";
    assert!(output.starts_with(verdict), "{output}");
    let warning = "src/a.gd:1 WARNING: syntax not understood, scores of this file may be wrong\n";
    assert!(output.contains(warning), "{output}");
}

#[test]
fn the_warning_names_the_line() {
    let source = function("before", 1) + "func bad(a)\n" + NESTED + &function("after", 1);
    let (_, output) = run(&project("syntax-line", &source), &[]);
    assert!(output.contains("src/a.gd:4 WARNING"), "{output}");
}

#[test]
fn an_unclosed_bracket_is_reported() {
    let (_, output) = run(
        &project("syntax-bracket", &format!("func bad(a:\n{NESTED}")),
        &[],
    );
    assert!(output.starts_with("INCOMPLETE: "), "{output}");
}

#[test]
fn findings_still_fail() {
    let source = function("bad", 3) + "func broken(a)\n" + NESTED;
    let (code, output) = run(&project("syntax-both", &source), &[]);
    assert_eq!(code, 1);
    let verdict = "FAIL: 1 over the limit in 1 files. 1 not fully measured, see WARNING.\n";
    assert!(output.starts_with(verdict), "{output}");
}

#[test]
fn json_names_the_line() {
    let folder = project("syntax-json", &format!("\nfunc bad(a)\n{NESTED}"));
    let (_, output) = run(&folder, &["--format", "json"]);
    let json: serde_json::Value = serde_json::from_str(&output).unwrap();
    let error = &json["syntax_errors"][0];
    assert!(error["path"].as_str().unwrap().ends_with("a.gd"), "{json}");
    assert_eq!(error["line"], 2);
}

#[test]
fn abstract_functions_need_no_body() {
    let source = "@abstract func a(x)\n\n@abstract\nfunc b(x) -> int\n\n# Text\n@abstract\n\
                  @rpc\nfunc c()\n\n@abstract class D:\n\t@abstract func e()\n\tfunc f():\n\t\tpass\n";
    let (code, output) = run(&project("syntax-abstract", source), &[]);
    assert_eq!(code, 0);
    assert!(output.starts_with("PASS: "), "{output}");
}
