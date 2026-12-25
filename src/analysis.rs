use std::{fs, iter, path::Path};

use anyhow::{Context, Result};

use crate::{
    collect,
    language::Language,
    lines,
    metric::{Metric, Scores},
    parse::parse,
    step::Steps,
    syntax,
};

/// Something that is measured and reported
#[derive(Debug, PartialEq, Eq)]
pub struct Entry {
    /// Unique within its file, e.g. `Inner.method` or `health.<set>`
    pub name: String,
    pub line: usize,
    pub scores: Scores,
    /// Why the scores are what they are
    pub steps: Steps,
}

pub struct Analysis {
    pub file: Entry,
    pub functions: Vec<Entry>,
    /// The line where the parser first lost track; the numbers may be off then.
    pub syntax_error: Option<usize>,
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
        syntax_error: syntax::first_error(root, &source, language.rules()),
    })
}

fn measure_file(code: &str) -> Entry {
    Entry {
        name: "<file>".to_owned(),
        line: 1,
        scores: Scores::from([(Metric::FileLines, lines::of_code(code))]),
        steps: Steps::new(),
    }
}
