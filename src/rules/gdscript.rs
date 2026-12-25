use std::iter;

use tree_sitter::Node;

use super::{Role, Rules};
use crate::tree::{Field, children, text};

pub struct GdScript;

impl Rules for GdScript {
    fn role(&self, node: Node, source: &str) -> Role {
        match node.kind() {
            "if_statement" | "for_statement" | "while_statement" => Role::Branch,
            "conditional_expression" => Role::Ternary,
            "match_statement" => Role::Switch,
            "elif_clause" => Role::ElseIf,
            "else_clause" => Role::Else,
            "pattern_guard" => Role::Case,
            "pattern_section" if !is_catch_all(node, source) => Role::Case,
            _ => Role::Plain,
        }
    }

    fn keyword(&self, node: Node) -> &'static str {
        match node.kind() {
            "if_statement" => "if",
            "for_statement" => "for",
            "while_statement" => "while",
            "conditional_expression" => "ternary",
            "match_statement" => "match",
            "elif_clause" => "elif",
            "else_clause" => "else",
            "pattern_guard" => "when",
            "pattern_section" => "match arm",
            "lambda" => "lambda",
            _ => "block",
        }
    }

    fn blocks<'a>(&self, parent: Node<'a>, field: Field, _child: Node<'a>) -> Vec<Node<'a>> {
        let nests = match parent.kind() {
            "if_statement" | "elif_clause" | "else_clause" | "for_statement"
            | "while_statement" | "match_statement" | "lambda" => field == Some("body"),
            "conditional_expression" => matches!(field, Some("left" | "right")),
            _ => false,
        };
        nests.then_some(parent).into_iter().collect()
    }

    fn unit_name<'a>(&self, node: Node, source: &'a str) -> Option<&'a str> {
        let fallback = match node.kind() {
            "function_definition" | "lambda" => "<lambda>",
            "constructor_definition" => "_init",
            "set_body" => "<set>",
            "get_body" => "<get>",
            _ => return None,
        };
        let name = node.child_by_field_name("name");
        Some(name.map_or(fallback, |name| text(name, source)))
    }

    /// Only abstract functions have no body, but the grammar also accepts a forgotten colon
    /// and then puts the body outside the function.
    fn lost_its_body(&self, node: Node, source: &str) -> bool {
        let is_function = matches!(
            node.kind(),
            "function_definition" | "constructor_definition"
        );
        is_function && node.child_by_field_name("body").is_none() && !is_abstract(node, source)
    }

    fn scope_name<'a>(&self, node: Node, source: &'a str) -> Option<&'a str> {
        matches!(node.kind(), "class_definition" | "variable_statement")
            .then(|| node.child_by_field_name("name"))
            .flatten()
            .map(|name| text(name, source))
    }
}

/// `_:` and `var x:` match anything, like `default`.
fn is_catch_all(section: Node, source: &str) -> bool {
    section
        .named_child(0)
        .is_some_and(|pattern| pattern.kind() == "pattern_binding" || text(pattern, source) == "_")
}

/// Annotations are inside the function, or in front of it when they are on their own line.
fn is_abstract(function: Node, source: &str) -> bool {
    let inside = children(function)
        .into_iter()
        .filter(|(_, child)| child.kind() == "annotations")
        .flat_map(|(_, annotations)| children(annotations))
        .map(|(_, annotation)| annotation);
    let before = iter::successors(function.prev_named_sibling(), Node::prev_named_sibling)
        .take_while(|node| node.kind() == "annotation");
    inside
        .chain(before)
        .any(|annotation| text(annotation, source) == "@abstract")
}
