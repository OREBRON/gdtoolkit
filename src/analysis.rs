use std::{fs, iter, path::Path};

use anyhow::{Context, Result};

use crate::{
    collect,
    language::Language,
    lines,
    metric::{Metric, Scores},
    parse::parse,
};

/// Something that is measured and reported
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// Unique within its file, e.g. `Inner.method` or `health.<set>`
    pub name: String,
    pub line: usize,
    pub scores: Scores,
}

pub struct Analysis {
    pub file: Entry,
    pub functions: Vec<Entry>,
    /// The parser recovered from errors, so the numbers may be off.
    pub has_syntax_errors: bool,
}

impl Analysis {
    /// The file itself, then its functions
    pub fn entries(&self) -> impl Iterator<Item = &Entry> {
        iter::once(&self.file).chain(&self.functions)
    }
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
        file: measure_file(&source),
        functions: collect::functions(root, &source, language.rules()),
        has_syntax_errors: root.has_error(),
    })
}

fn measure_file(code: &str) -> Entry {
    Entry {
        name: "<file>".to_owned(),
        line: 1,
        scores: Scores::from([(Metric::FileLines, lines::of_code(code))]),
    }
}
