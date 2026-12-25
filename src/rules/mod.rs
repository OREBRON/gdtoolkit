//! Maps each grammar's nodes onto the concepts the metrics share.

pub mod gdscript;
pub mod shader;

use tree_sitter::Node;

use crate::tree::Field;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    /// `if` and loops
    Branch,
    Ternary,
    /// `match` and `switch`
    Switch,
    ElseIf,
    Else,
    /// A non-default `match`/`switch` arm, or a `when` guard
    Case,
    Plain,
}

pub trait Rules {
    fn role(&self, node: Node, source: &str) -> Role;

    /// What to call a node that costs something, or a block.
    fn keyword(&self, node: Node) -> &'static str;

    /// The blocks that `child` is in because it fills `field` of `parent`, from the outside in.
    /// Each is a nesting level.
    fn blocks<'a>(&self, parent: Node<'a>, field: Field, child: Node<'a>) -> Vec<Node<'a>>;

    /// The name to report if `node` is measured on its own.
    fn unit_name<'a>(&self, node: Node, source: &'a str) -> Option<&'a str>;

    /// Whether `node` is a function whose body the grammar left out without an error.
    fn lost_its_body(&self, _node: Node, _source: &str) -> bool {
        false
    }

    /// The name that `node` adds in front of the functions inside it.
    fn scope_name<'a>(&self, _node: Node, _source: &'a str) -> Option<&'a str> {
        None
    }
}
