use std::{fs, path::Path};

use anyhow::{Context, Result};
use tree_sitter::Node;

use crate::{
    cognitive, cyclomatic, language::Language, parse::parse, rules::Rules, tree::children,
};

#[derive(Debug, PartialEq, Eq)]
pub struct Function {
    pub name: String,
    pub line: usize,
    pub cognitive: u32,
    pub cyclomatic: u32,
}

pub struct Analysis {
    pub functions: Vec<Function>,
    /// The parser recovered from errors, so the numbers may be off.
    pub has_syntax_errors: bool,
}

pub fn analyze_file(path: &Path, language: Language) -> Result<Analysis> {
    let source =
        fs::read_to_string(path).with_context(|| format!("cannot read {}", path.display()))?;
    analyze(&source, language)
}

pub fn analyze(source: &str, language: Language) -> Result<Analysis> {
    let (source, tree) = parse(source, language)?;
    let mut functions = Vec::new();
    collect(tree.root_node(), &source, language.rules(), &mut functions);
    Ok(Analysis {
        functions,
        has_syntax_errors: tree.root_node().has_error(),
    })
}

/// Measures the outermost functions; lambdas inside them count toward their owner.
fn collect(node: Node, source: &str, rules: &dyn Rules, found: &mut Vec<Function>) {
    if let Some(name) = rules.unit_name(node, source) {
        found.push(Function {
            name: name.to_owned(),
            line: node.start_position().row + 1,
            cognitive: cognitive::measure(node, name, source, rules),
            cyclomatic: cyclomatic::measure(node, source, rules),
        });
        return;
    }
    for (_, child) in children(node) {
        collect(child, source, rules, found);
    }
}
