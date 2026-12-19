use std::iter::successors;

use tree_sitter::Node;

use super::{Role, Rules};
use crate::tree::{Field, text};

pub struct Shader;

impl Rules for Shader {
    fn role(&self, node: Node, _source: &str) -> Role {
        match node.kind() {
            "if_statement" if is_else_if(node) => Role::ElseIf,
            "if_statement" | "for_statement" | "while_statement" | "do_statement" => Role::Branch,
            "ternary_expression" => Role::Ternary,
            "switch_statement" => Role::Switch,
            "else_clause" if !holds_else_if(node) => Role::Else,
            "case_statement" if node.child_by_field_name("value").is_some() => Role::Case,
            _ => Role::Plain,
        }
    }

    fn nesting(&self, parent: Node, field: Field, child: Node) -> u32 {
        let nests = match parent.kind() {
            "if_statement" | "while_statement" | "do_statement" => field == Some("consequence"),
            "switch_statement" => field == Some("block"),
            "ternary_expression" => matches!(field, Some("consequence" | "alternative")),
            "else_clause" => child.kind() != "if_statement",
            _ => false,
        };
        u32::from(nests) + enclosing_for_loops(child)
    }

    fn unit_name<'a>(&self, node: Node, source: &'a str) -> Option<&'a str> {
        (node.kind() == "function_definition")
            .then(|| node.child_by_field_name("declarator"))
            .flatten()
            .map(|name| text(name, source))
    }
}

fn is_else_if(node: Node) -> bool {
    node.parent().is_some_and(|p| p.kind() == "else_clause")
}

fn holds_else_if(clause: Node) -> bool {
    clause
        .named_child(0)
        .is_some_and(|c| c.kind() == "if_statement")
}

/// The grammar puts a `for` body next to its `for_statement`, not inside it.
fn enclosing_for_loops(node: Node) -> u32 {
    successors(node.prev_named_sibling(), Node::prev_named_sibling)
        .take_while(|n| n.kind() == "for_statement")
        .fold(0, |count, _| count + 1)
}
