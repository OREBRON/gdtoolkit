use anyhow::{Context, Result};
use tree_sitter::{Node, Parser, Tree};

use crate::{language::Language, tree::children};

/// Parses `source` with its comments blanked out, and returns that text with the tree.
///
/// The GDScript grammar ends a block early, without reporting an error, when the block opens
/// with a comment and a less indented comment follows. Parsing again without comments avoids it.
pub fn parse(source: &str, language: Language) -> Result<(String, Tree)> {
    let mut parser = Parser::new();
    parser.set_language(&language.grammar())?;
    let draft = parser.parse(source, None).context("parser gave no tree")?;
    let mut bytes = source.as_bytes().to_vec();
    blank_comments(draft.root_node(), &mut bytes);
    let code = String::from_utf8(bytes)?;
    let tree = parser.parse(&code, None).context("parser gave no tree")?;
    Ok((code, tree))
}

/// Overwrites comments with spaces, so every position stays the same.
fn blank_comments(node: Node, bytes: &mut [u8]) {
    if matches!(node.kind(), "comment" | "region_start" | "region_end") {
        let comment = bytes[node.byte_range()].iter_mut();
        comment
            .filter(|b| !b.is_ascii_whitespace())
            .for_each(|b| *b = b' ');
        return;
    }
    for (_, child) in children(node) {
        blank_comments(child, bytes);
    }
}
