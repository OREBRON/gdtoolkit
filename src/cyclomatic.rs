//! Cyclomatic complexity: one path plus one per decision point.

use tree_sitter::Node;

use crate::{
    logical,
    rules::{Role, Rules},
    step::Step,
    tree::children,
};

pub fn measure(unit: Node, source: &str, rules: &dyn Rules) -> Vec<Step> {
    let mut steps = vec![Step::new(unit, "function")];
    decisions(unit, source, rules, &mut steps);
    steps.sort_by_key(|step| step.line);
    steps
}

fn decisions(node: Node, source: &str, rules: &dyn Rules, steps: &mut Vec<Step>) {
    match rules.role(node, source) {
        Role::Branch | Role::Ternary | Role::ElseIf | Role::Case => {
            steps.push(Step::new(node, rules.keyword(node)));
        }
        Role::Switch | Role::Else => (),
        Role::Plain => steps.extend(logical::operator(node).map(|op| Step::new(op.node, op.name))),
    }
    for (_, child) in children(node) {
        decisions(child, source, rules, steps);
    }
}
