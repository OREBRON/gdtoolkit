use tree_sitter::Node;

use crate::{
    rules::{Role, Rules},
    step::Step,
    tree::children,
};

/// The deepest chain of blocks inside `node`, from the outside in. Ternaries are not blocks.
pub fn deepest(node: Node, source: &str, rules: &dyn Rules) -> Vec<Step> {
    let mut deepest = Vec::new();
    for (field, child) in children(node) {
        let mut blocks = rules.blocks(node, field, child);
        blocks.retain(|&block| rules.role(block, source) != Role::Ternary);
        let blocks = blocks.into_iter();
        let mut chain: Vec<_> = blocks.map(|b| Step::new(b, rules.keyword(b))).collect();
        chain.extend(self::deepest(child, source, rules));
        if chain.len() > deepest.len() {
            deepest = chain;
        }
    }
    deepest
}
