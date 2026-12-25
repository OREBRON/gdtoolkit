//! What a score is made of.

use std::collections::BTreeMap;

use serde::Serialize;
use tree_sitter::Node;

use crate::metric::Metric;

/// One reason for a score. The costs of all steps add up to it.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Step {
    pub line: usize,
    /// The keyword or kind of code, e.g. `elif`
    pub kind: &'static str,
    pub cost: u32,
    /// How many blocks around it made it more expensive
    #[serde(skip_serializing_if = "is_zero")]
    pub nested: u32,
}

/// Only for metrics that can be explained line by line
pub type Steps = BTreeMap<Metric, Vec<Step>>;

impl Step {
    /// Costs 1
    pub fn new(node: Node, kind: &'static str) -> Self {
        Self {
            line: line(node),
            kind,
            cost: 1,
            nested: 0,
        }
    }

    /// Costs 1 more for each block around it
    pub fn nested(node: Node, kind: &'static str, nested: u32) -> Self {
        Self {
            cost: 1 + nested,
            nested,
            ..Self::new(node, kind)
        }
    }
}

/// Where the reason is: a ternary can begin many lines before its `if` or `?`.
fn line(node: Node) -> usize {
    let mut cursor = node.walk();
    let keyword = match node.kind() {
        "conditional_expression" => "if",
        "ternary_expression" => "?",
        _ => return node.start_position().row + 1,
    };
    let keyword = node.children(&mut cursor).find(|c| c.kind() == keyword);
    keyword.unwrap_or(node).start_position().row + 1
}

pub fn total(steps: &[Step]) -> u32 {
    steps.iter().map(|step| step.cost).sum()
}

fn is_zero(number: &u32) -> bool {
    *number == 0
}
