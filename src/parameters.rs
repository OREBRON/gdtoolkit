use tree_sitter::Node;

/// The number of parameters that `unit` declares. Both grammars name the field alike.
pub fn count(unit: Node) -> u32 {
    unit.child_by_field_name("parameters")
        .map_or(0, |list| list.named_child_count() as u32)
}
