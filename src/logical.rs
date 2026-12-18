//! `and`/`or` handling, shared by both grammars.

use tree_sitter::Node;

/// The normalized operator if `node` is a logical expression.
pub fn operator(node: Node) -> Option<&'static str> {
    let field = match node.kind() {
        "binary_operator" => "op",
        "binary_expression" => "operator",
        _ => return None,
    };
    match node.child_by_field_name(field)?.kind() {
        "and" | "&&" => Some("and"),
        "or" | "||" => Some("or"),
        "^^" => Some("xor"),
        _ => None,
    }
}

/// Runs of the same operator: `a and b and c` is 1, `a and b or c` is 2.
pub fn sequences(node: Node) -> u32 {
    if operator(node).is_none() || is_continuation(node) {
        return 0;
    }
    let mut operators = Vec::new();
    flatten(node, &mut operators);
    operators.dedup();
    operators.len() as u32
}

/// Part of a larger logical expression that is already counted at its top.
fn is_continuation(node: Node) -> bool {
    let mut parent = node.parent();
    while let Some(group) = parent.filter(is_group) {
        parent = group.parent();
    }
    parent.is_some_and(|p| operator(p).is_some())
}

fn flatten(node: Node, operators: &mut Vec<&'static str>) {
    if is_group(&node) {
        flatten_child(node.named_child(0), operators);
    } else if let Some(op) = operator(node) {
        flatten_child(node.child_by_field_name("left"), operators);
        operators.push(op);
        flatten_child(node.child_by_field_name("right"), operators);
    }
}

fn flatten_child(child: Option<Node>, operators: &mut Vec<&'static str>) {
    if let Some(child) = child {
        flatten(child, operators);
    }
}

fn is_group(node: &Node) -> bool {
    matches!(
        node.kind(),
        "parenthesized_expression" | "parenthical_expression"
    )
}
