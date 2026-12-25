//! `and`/`or` handling, shared by both grammars.

use tree_sitter::Node;

use crate::step::Step;

/// An `and` or `or` in the code
#[derive(Clone, Copy)]
pub struct Operator<'a> {
    /// Normalized, so that `&&` is `and`
    pub name: &'static str,
    pub node: Node<'a>,
}

/// The operator if `node` is a logical expression.
pub fn operator(node: Node<'_>) -> Option<Operator<'_>> {
    let field = match node.kind() {
        "binary_operator" => "op",
        "binary_expression" => "operator",
        _ => return None,
    };
    let node = node.child_by_field_name(field)?;
    let name = match node.kind() {
        "and" | "&&" => "and",
        "or" | "||" => "or",
        "^^" => "xor",
        _ => return None,
    };
    Some(Operator { name, node })
}

/// Runs of the same operator: `a and b and c` is 1, `a and b or c` is 2.
pub fn sequences(node: Node) -> Vec<Step> {
    if operator(node).is_none() || is_continuation(node) {
        return Vec::new();
    }
    let mut operators = Vec::new();
    flatten(node, &mut operators);
    operators.dedup_by_key(|operator| operator.name);
    let steps = operators.into_iter().map(|op| Step::new(op.node, op.name));
    steps.collect()
}

/// Part of a larger logical expression that is already counted at its top.
fn is_continuation(node: Node) -> bool {
    let mut parent = node.parent();
    while let Some(group) = parent.filter(is_group) {
        parent = group.parent();
    }
    parent.is_some_and(|p| operator(p).is_some())
}

fn flatten<'a>(node: Node<'a>, operators: &mut Vec<Operator<'a>>) {
    if is_group(&node) {
        flatten_child(node.named_child(0), operators);
    } else if let Some(op) = operator(node) {
        flatten_child(node.child_by_field_name("left"), operators);
        operators.push(op);
        flatten_child(node.child_by_field_name("right"), operators);
    }
}

fn flatten_child<'a>(child: Option<Node<'a>>, operators: &mut Vec<Operator<'a>>) {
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
