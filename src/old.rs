//! What a file scored in the base.

use anyhow::Result;

use crate::{analysis, baseline::Known, language::Language};

/// The base version of a file; empty if the file is new
#[derive(Default)]
pub struct Old {
    pub scores: Known,
    /// Where the parser lost track of the base version, so that `scores` may be wrong
    pub syntax_error: Option<usize>,
}

impl Old {
    /// A version that is not valid UTF-8 can still be measured: the rest of it counts.
    pub fn measure(content: &[u8], language: Language) -> Result<Self> {
        let analysis = analysis::analyze(&String::from_utf8_lossy(content), language)?;
        let scores = analysis.entries();
        Ok(Self {
            scores: scores
                .map(|entry| (entry.name.clone(), entry.scores.clone()))
                .collect(),
            syntax_error: analysis.syntax_error,
        })
    }
}
