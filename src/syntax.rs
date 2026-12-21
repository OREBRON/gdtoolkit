//! Finds code that the parser could not read, so that it is not taken for simple code.

use tree_sitter::Node;

use crate::rules::Rules;

/// The line where the parser first lost track
pub fn first_error(root: Node, source: &str, rules: &dyn Rules) -> Option<usize> {
    let inside = first_error_inside(root, source, rules);
    inside.or(root.has_error().then_some(1))
}

fn first_error_inside(parent: Node, source: &str, rules: &dyn Rules) -> Option<usize> {
    let mut cursor = parent.walk();
    parent.children(&mut cursor).find_map(|node| {
        if node.is_error() || node.is_missing() || rules.lost_its_body(node, source) {
            return Some(node.start_position().row + 1);
        }
        first_error_inside(node, source, rules)
    })
}
