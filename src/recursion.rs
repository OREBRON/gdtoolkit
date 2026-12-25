use tree_sitter::Node;

use crate::tree::{children, text};

/// The first direct call to `name` in `node`: `name()` or `self.name()`.
///
/// Only GDScript nodes match; the shader language forbids recursion.
pub fn first_call<'a>(node: Node<'a>, name: &str, source: &str) -> Option<Node<'a>> {
    if callee(node, source) == Some(name) {
        return Some(node);
    }
    let mut inside = children(node).into_iter();
    inside.find_map(|(_, child)| first_call(child, name, source))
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
