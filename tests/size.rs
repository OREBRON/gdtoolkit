use gdtoolkit::{
    analysis::{Function, analyze},
    language::Language,
    metric::Metric,
};

fn first(source: &str, language: Language) -> Function {
    let analysis = analyze(source, language).unwrap();
    assert!(!analysis.has_syntax_errors, "{source}");
    analysis.functions.into_iter().next().unwrap()
}

fn gd(source: &str, metric: Metric) -> u32 {
    first(source, Language::GdScript).scores[&metric]
}

fn shader(source: &str, metric: Metric) -> u32 {
    first(source, Language::Shader).scores[&metric]
}

#[test]
fn function_lines_skip_blanks_and_comments() {
    let source =
        "# before\nfunc f():\n\t# note\n\n\tvar a = 1 # why\n\treturn a\n\nfunc g():\n\tpass\n";
    assert_eq!(gd(source, Metric::FunctionLines), 3);
    let source = "void f() {\n\t/* one\n\ttwo */\n\n\tx = 1; // why\n}\n";
    assert_eq!(shader(source, Metric::FunctionLines), 3);
}
