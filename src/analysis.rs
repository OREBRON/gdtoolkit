use std::{fs, path::Path};

use anyhow::{Context, Result};

use crate::{collect, language::Language, metric::Scores, parse::parse};

/// Something that is measured and reported
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// Unique within its file, e.g. `Inner.method` or `health.<set>`
    pub name: String,
    pub line: usize,
    pub scores: Scores,
}

pub struct Analysis {
    pub functions: Vec<Entry>,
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
    let root = tree.root_node();
    Ok(Analysis {
        functions: collect::functions(root, &source, language.rules()),
        has_syntax_errors: root.has_error(),
    })
}
