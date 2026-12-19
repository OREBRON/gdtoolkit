use tree_sitter::Node;

use crate::{
    rules::{Role, Rules},
    tree::children,
};

/// How many blocks deep the code inside `node` goes. Ternaries are not blocks.
pub fn depth(node: Node, source: &str, rules: &dyn Rules) -> u32 {
    let is_block = rules.role(node, source) != Role::Ternary;
    children(node)
        .into_iter()
        .map(|(field, child)| {
            let own = u32::from(is_block) * rules.nesting(node, field, child);
            own + depth(child, source, rules)
        })
        .max()
        .unwrap_or(0)
}
