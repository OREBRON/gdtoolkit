//! Cyclomatic complexity: one path plus one per decision point.

use tree_sitter::Node;

use crate::{
    logical,
    rules::{Role, Rules},
    tree::children,
};

pub fn measure(unit: Node, source: &str, rules: &dyn Rules) -> u32 {
    1 + decisions(unit, source, rules)
}

fn decisions(node: Node, source: &str, rules: &dyn Rules) -> u32 {
    let own = match rules.role(node, source) {
        Role::Branch | Role::Ternary | Role::ElseIf | Role::Case => 1,
        Role::Switch | Role::Else => 0,
        Role::Plain => logical::operator(node).is_some().into(),
    };
    let nested: u32 = children(node)
        .into_iter()
        .map(|(_, child)| decisions(child, source, rules))
        .sum();
    own + nested
}
