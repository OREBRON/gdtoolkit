use gdtoolkit::{
    analysis::{Function, analyze},
    language::Language,
    metric::Metric,
};

fn scores(function: &Function) -> (u32, u32) {
    (
        function.scores[&Metric::Cognitive],
        function.scores[&Metric::Cyclomatic],
    )
}

/// (cognitive, cyclomatic) of a function `f` with the given body.
fn measure(body: &str) -> (u32, u32) {
    let source = format!("func f(a, b, c):\n\t{}\n", body.replace('\n', "\n\t"));
    let analysis = analyze(&source, Language::GdScript).unwrap();
    assert!(!analysis.has_syntax_errors, "{source}");
    let [function] = &analysis.functions[..] else {
        panic!("expected one function")
    };
    scores(function)
}

#[test]
fn straight_line_code_is_free() {
    assert_eq!(measure("return a + b"), (0, 1));
}

#[test]
fn else_branches_cost_one_each() {
    assert_eq!(
        measure("if a:\n\tpass\nelif b:\n\tpass\nelse:\n\tpass"),
        (3, 3)
    );
}

#[test]
fn nesting_adds_up() {
    // if 1, for 2, while 3
    assert_eq!(
        measure("if a:\n\tfor i in b:\n\t\twhile c:\n\t\t\tbreak"),
        (6, 4)
    );
}

#[test]
fn else_body_is_nested() {
    // if 1, else 1, inner if 2
    assert_eq!(measure("if a:\n\tpass\nelse:\n\tif b:\n\t\tpass"), (4, 3));
}

#[test]
fn logical_operators_count_per_sequence() {
    assert_eq!(measure("return a and b and c"), (1, 3));
    assert_eq!(measure("return a and b or c"), (2, 3));
    assert_eq!(measure("return a and (b and c)"), (1, 3));
    assert_eq!(measure("return a and not (b and c)"), (2, 3));
    assert_eq!(measure("return a && b and c"), (1, 3));
}

#[test]
fn match_counts_once_but_every_arm_is_a_path() {
    // match 1, if 2; paths: 1 + arm + arm + guard + if
    let body = "match a:\n\t1:\n\t\tif b:\n\t\t\tpass\n\t2 when c:\n\t\tpass\n\t_:\n\t\tpass";
    assert_eq!(measure(body), (3, 5));
}

#[test]
fn ternary_and_lambda_nest() {
    assert_eq!(measure("return 1 if a else (2 if b else 3)"), (3, 3));
    assert_eq!(measure("var g = func():\n\tif a:\n\t\tpass"), (2, 2));
}

#[test]
fn recursion_costs_one() {
    assert_eq!(measure("f(a, b, c)\nself.f(a, b, c)"), (1, 1));
    assert_eq!(measure("super.f(a, b, c)\nb.f()"), (0, 1));
}

#[test]
fn comments_do_not_cut_the_function_short() {
    assert_eq!(
        measure("# é\n# x\nif a:\n\t# y\n# z\n\tif b:\n\t\tpass").0,
        3
    );
    let source = "func f(a):\n\t# note\n#old\n#region r\n\tif a == \"#\":\n\t\tpass\n#endregion\n";
    let functions = analyze(source, Language::GdScript).unwrap().functions;
    assert_eq!((functions.len(), scores(&functions[0]).0), (1, 1));
}

#[test]
fn accessors_constructors_and_inner_classes_are_measured() {
    let source = "var x: int:\n\tset(v):\n\t\tif v:\n\t\t\tx = v\n\tget:\n\t\treturn x\n\
                  func _init():\n\tpass\nclass A:\n\tfunc g():\n\t\tpass\n";
    let analysis = analyze(source, Language::GdScript).unwrap();
    let found: Vec<_> = analysis
        .functions
        .iter()
        .map(|f| (f.name.as_str(), f.line, scores(f).0))
        .collect();
    assert_eq!(
        found,
        [
            ("x.<set>", 2, 1),
            ("x.<get>", 5, 0),
            ("_init", 7, 0),
            ("A.g", 10, 0)
        ]
    );
}

#[test]
fn names_are_unique_within_a_file() {
    let source = "var a = [func(): pass, func(): pass]\nclass B:\n\tclass C:\n\t\tfunc g():\n\t\t\tg()\n\
                  func g():\n\tpass\n";
    let functions = analyze(source, Language::GdScript).unwrap().functions;
    let names: Vec<_> = functions.iter().map(|f| f.name.as_str()).collect();
    assert_eq!(names, ["a.<lambda>", "a.<lambda>#2", "B.C.g", "g"]);
    assert_eq!(scores(&functions[2]).0, 1, "recursion uses the plain name");
}
