use tree_sitter::Node;

use crate::tree::{children, text};

/// Whether `node` contains a direct call to `name`: `name()` or `self.name()`.
///
/// Only GDScript nodes match; the shader language forbids recursion.
pub fn calls(node: Node, name: &str, source: &str) -> bool {
    callee(node, source) == Some(name)
        || children(node)
            .into_iter()
            .any(|(_, child)| calls(child, name, source))
}

fn callee<'a>(node: Node, source: &'a str) -> Option<&'a str> {
    let first = node.named_child(0)?;
    match node.kind() {
        "call" => Some(text(first, source)),
        "attribute" if text(first, source) == "self" => self_method(node, source),
        _ => None,
    }
}

fn self_method<'a>(attribute: Node, source: &'a str) -> Option<&'a str> {
    let call = attribute
        .named_child(1)
        .filter(|n| n.kind() == "attribute_call")?;
    Some(text(call.named_child(0)?, source))
}
