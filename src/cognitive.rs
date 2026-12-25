//! Cognitive complexity, following the SonarSource definition.

use tree_sitter::Node;

use crate::{
    logical, recursion,
    rules::{Role, Rules},
    step::Step,
    tree::children,
};

pub fn measure(unit: Node, name: &str, source: &str, rules: &dyn Rules) -> Vec<Step> {
    let mut steps = Vec::new();
    for (_, child) in children(unit) {
        walk(child, 0, source, rules, &mut steps);
    }
    let call = recursion::first_call(unit, name, source);
    steps.extend(call.map(|call| Step::new(call, "recursion")));
    steps.sort_by_key(|step| step.line);
    steps
}

fn walk(node: Node, nesting: u32, source: &str, rules: &dyn Rules, steps: &mut Vec<Step>) {
    match rules.role(node, source) {
        Role::Branch | Role::Ternary | Role::Switch => {
            steps.push(Step::nested(node, rules.keyword(node), nesting));
        }
        Role::ElseIf | Role::Else => steps.push(Step::new(node, rules.keyword(node))),
        Role::Case | Role::Plain => steps.extend(logical::sequences(node)),
    }
    for (field, child) in children(node) {
        let deeper = nesting + rules.blocks(node, field, child).len() as u32;
        walk(child, deeper, source, rules, steps);
    }
}
