use gdtoolkit::{analysis::analyze, language::Language, metric::Metric};

/// (cognitive, cyclomatic) of a shader function with the given body.
fn measure(body: &str) -> (u32, u32) {
    let source = format!("shader_type spatial;\nvoid fragment() {{ {body} }}\n");
    let analysis = analyze(&source, Language::Shader).unwrap();
    assert_eq!(analysis.syntax_error, None, "{source}");
    let [function] = &analysis.functions[..] else {
        panic!("expected one function")
    };
    assert_eq!((function.name.as_str(), function.line), ("fragment", 2));
    (
        function.scores[&Metric::Cognitive],
        function.scores[&Metric::Cyclomatic],
    )
}

#[test]
fn else_if_is_one_chain() {
    assert_eq!(
        measure("if (a) { x = 1; } else if (b) { x = 2; } else { x = 3; }"),
        (3, 3)
    );
}

#[test]
fn if_inside_else_block_is_nested() {
    assert_eq!(
        measure("if (a) { x = 1; } else { if (b) { x = 2; } }"),
        (4, 3)
    );
}

#[test]
fn for_body_is_nested() {
    let head = "for (int i = 0; i < 3; i++)";
    assert_eq!(
        measure(&format!("{head} {{ if (a) {{ x = 1; }} }}")),
        (3, 3)
    );
    assert_eq!(
        measure(&format!("{head} // note\n {{ if (a) {{ x = 1; }} }}")),
        (3, 3)
    );
    assert_eq!(
        measure(&format!("{head} {head} {{ if (a) {{ x = 1; }} }}")),
        (6, 4)
    );
    assert_eq!(
        measure(&format!("{head} {{ x = 1; }} if (a) {{ x = 1; }}")),
        (2, 3)
    );
}

#[test]
fn for_without_braces_around_it_is_nested() {
    let body = "for (;;) { if (b) { x = 1; } }";
    for head in ["if (a)", "while (a)"] {
        // head 1, for 2, if 3
        assert_eq!(measure(&format!("{head} {body}")), (6, 4), "{head}");
        assert_eq!(measure(&format!("{head} {{ {body} }}")), (6, 4), "{head}");
        // The code after it is not in the loop.
        let after = format!("{head} {body} if (c) {{ x = 1; }}");
        assert_eq!(measure(&after), (7, 5), "{head}");
    }
    assert_eq!(measure(&format!("do {body} while (a);")), (6, 4));
    // if 1, else 1, for 2, if 3
    let otherwise = format!("if (a) {{ x = 1; }} else {body}");
    assert_eq!(measure(&otherwise), (7, 4));
    // if 1, else if 1, for 2, if 3
    let otherwise = format!("if (a) {{ x = 1; }} else if (c) {body}");
    assert_eq!(measure(&otherwise), (7, 5));
    // if 1, for 2, for 3, if 4
    assert_eq!(measure(&format!("if (a) for (;;) {body}")), (10, 5));
}

#[test]
fn while_and_do_nest() {
    assert_eq!(measure("while (a) { if (b) { x = 1; } }"), (3, 3));
    assert_eq!(measure("do { if (b) { x = 1; } } while (a);"), (3, 3));
}

#[test]
fn switch_counts_once() {
    let body =
        "switch (i) { case 0: x = 1; break; case 1: if (a) { x = 2; } break; default: break; }";
    assert_eq!(measure(body), (3, 4));
}

#[test]
fn expressions_count() {
    assert_eq!(measure("x = a && b || c ? 1.0 : 2.0;"), (3, 4));
}
