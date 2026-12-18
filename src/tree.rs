use tree_sitter::Node;

pub type Field<'a> = Option<&'a str>;

/// Named children together with the grammar field they fill.
pub fn children(node: Node<'_>) -> Vec<(Field<'_>, Node<'_>)> {
    let mut cursor = node.walk();
    let mut found = Vec::new();
    let mut more = cursor.goto_first_child();
    while more {
        if cursor.node().is_named() {
            found.push((cursor.field_name(), cursor.node()));
        }
        more = cursor.goto_next_sibling();
    }
    found
}

pub fn text<'a>(node: Node, source: &'a str) -> &'a str {
    &source[node.byte_range()]
}
