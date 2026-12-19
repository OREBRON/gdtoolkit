//! Cognitive complexity, following the SonarSource definition.

use tree_sitter::Node;

use crate::{
    logical, recursion,
    rules::{Role, Rules},
    tree::children,
};

pub fn measure(unit: Node, name: &str, source: &str, rules: &dyn Rules) -> u32 {
    let body: u32 = children(unit)
        .into_iter()
        .map(|(_, child)| walk(child, 0, source, rules))
        .sum();
    body + u32::from(recursion::calls(unit, name, source))
}

fn walk(node: Node, nesting: u32, source: &str, rules: &dyn Rules) -> u32 {
    let own = match rules.role(node, source) {
        Role::Branch | Role::Ternary | Role::Switch => 1 + nesting,
        Role::ElseIf | Role::Else => 1,
        Role::Case | Role::Plain => logical::sequences(node),
    };
    let nested: u32 = children(node)
        .into_iter()
        .map(|(field, child)| {
            let deeper = nesting + rules.nesting(node, field, child);
            walk(child, deeper, source, rules)
        })
        .sum();
    own + nested
}
