use gdtoolkit::{
    analysis::{Entry, analyze},
    language::Language,
    metric::Metric,
};

fn first(source: &str, language: Language) -> Entry {
    let analysis = analyze(source, language).unwrap();
    assert_eq!(analysis.syntax_error, None, "{source}");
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

#[test]
fn every_kind_of_parameter_counts() {
    let source = "func f(a, b: int, c = 1, d: int = 2, e := 3):\n\tvar g = func(x, y): pass\n";
    assert_eq!(gd(source, Metric::Parameters), 5);
    assert_eq!(gd("func f():\n\tpass\n", Metric::Parameters), 0);
    assert_eq!(
        gd("func f(a, # why\n\t\tb):\n\tpass\n", Metric::Parameters),
        2
    );
    let source = "void f(float a, inout vec3 b) { b.x = a; }\n";
    assert_eq!(shader(source, Metric::Parameters), 2);
    assert_eq!(shader("void f() { }\n", Metric::Parameters), 0);
}

#[test]
fn nesting_is_the_deepest_block() {
    let depth = |body: &str| gd(&format!("func f(a):\n\t{body}\n"), Metric::Nesting);
    assert_eq!(depth("return 1 if a else (2 if a else 3)"), 0);
    assert_eq!(depth("if a:\n\t\tpass\n\telif a:\n\t\tpass"), 1);
    assert_eq!(
        depth("if a:\n\t\tfor i in a:\n\t\t\tpass\n\tif a:\n\t\tpass"),
        2
    );
    assert_eq!(depth("match a:\n\t\t1:\n\t\t\tif a:\n\t\t\t\tpass"), 2);
    assert_eq!(depth("a.map(func(x):\n\t\tif x:\n\t\t\tpass\n\t)"), 2);
}

#[test]
fn shader_nesting_is_the_deepest_block() {
    let depth = |body: &str| shader(&format!("void f() {{ {body} }}\n"), Metric::Nesting);
    let head = "for (int i = 0; i < 3; i++)";
    assert_eq!(depth("x = a ? 1.0 : 2.0;"), 0);
    assert_eq!(
        depth("if (a) { x = 1; } else if (b) { x = 2; } else { x = 3; }"),
        1
    );
    assert_eq!(
        depth(&format!("{head} {{ {head} {{ if (a) {{ x = 1; }} }} }}")),
        3
    );
}

#[test]
fn file_lines_skip_blanks_and_comments() {
    let source = "# note\nextends Node\n\nvar a = 1\n#region r\nfunc f():\n\tpass\n#endregion\n";
    let file = analyze(source, Language::GdScript).unwrap().file;
    assert_eq!(
        (file.name.as_str(), file.scores[&Metric::FileLines]),
        ("<file>", 4)
    );
}
