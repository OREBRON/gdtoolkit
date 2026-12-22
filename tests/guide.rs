//! The guide for LLM agents has to match what the tool does.

use std::process::Command;

use gdtoolkit::{
    analysis::analyze,
    language::Language,
    metric::{Metric, Scores},
};

fn print(argument: &str) -> String {
    let output = Command::new(env!("CARGO_BIN_EXE_gdtoolkit"))
        .arg(argument)
        .output()
        .unwrap();
    assert!(output.status.success());
    String::from_utf8(output.stdout).unwrap()
}

#[test]
fn help_points_agents_to_the_guide() {
    let pointer = "LLM agents: run with --help-llm for the full guide";
    assert!(print("--help").contains(pointer));
    assert!(print("-h").contains(pointer));
    assert!(print("--help-llm").starts_with("# gdtoolkit guide for LLM agents\n"));
}

/// `--baseline` does not count as `--base`.
fn names(guide: &str, option: &str) -> bool {
    let is_end = |c: char| !c.is_ascii_lowercase() && c != '-';
    guide
        .split("--")
        .any(|rest| rest.split(is_end).next() == Some(option))
}

#[test]
fn every_option_is_explained() {
    let guide = print("--help-llm");
    let help = print("--help");
    let options = help
        .lines()
        .filter_map(|line| line.trim_start().strip_prefix("--"));
    for option in options.map(|line| line.split(' ').next().unwrap()) {
        let is_known = option == "help-llm" || names(&guide, option);
        assert!(is_known, "--{option} is missing");
    }
}

#[test]
fn every_metric_has_its_default_limit() {
    let guide = print("--help-llm");
    for metric in Metric::ALL {
        let row = format!("| {} | {} |", metric.name(), metric.default_limit());
        assert!(guide.contains(&row), "{row}");
    }
}

#[test]
fn the_example_scores_as_stated() {
    let guide = print("--help-llm");
    let scores = |number: usize| -> Scores {
        let code = guide.split("```gdscript\n").nth(number).unwrap();
        let code = code.split("```").next().unwrap();
        let analysis = analyze(code, Language::GdScript).unwrap();
        assert_eq!(analysis.syntax_error, None);
        analysis.functions[0].scores.clone()
    };
    let (before, after) = (scores(1), scores(2));
    assert_eq!(
        (before[&Metric::Cognitive], before[&Metric::Nesting]),
        (10, 4)
    );
    assert_eq!((after[&Metric::Cognitive], after[&Metric::Nesting]), (2, 1));
}
