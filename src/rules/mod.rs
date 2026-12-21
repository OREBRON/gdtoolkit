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

    /// Nesting levels `child` gains by sitting in `field` of `parent`.
    fn nesting(&self, parent: Node, field: Field, child: Node) -> u32;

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
