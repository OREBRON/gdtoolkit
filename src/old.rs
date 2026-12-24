//! What a file scored in the base.

use std::iter;

use anyhow::Result;
use serde::{Deserialize, Serialize};

use crate::{
    analysis::{self, Analysis},
    baseline::Known,
    language::Language,
};

/// The base version of a file; empty if the file is new
#[derive(Clone, Default, Serialize, Deserialize)]
pub struct Old {
    pub scores: Known,
    /// Where the parser lost track of the base version, so that `scores` may be wrong
    pub syntax_error: Option<usize>,
}

impl Old {
    /// A version that is not valid UTF-8 can still be measured: the rest of it counts.
    pub fn measure(content: &[u8], language: Language) -> Result<Self> {
        analysis::analyze(&String::from_utf8_lossy(content), language).map(Self::from)
    }

    /// Adds the entries that are only in `other`, and keeps the higher score of the rest.
    pub fn raise_to(&mut self, other: &Known) {
        for (name, scores) in other {
            let own = self.scores.entry(name.clone()).or_default();
            for (&metric, &score) in scores {
                let own = own.entry(metric).or_default();
                *own = score.max(*own);
            }
        }
    }
}

impl From<Analysis> for Old {
    fn from(analysis: Analysis) -> Self {
        let entries = iter::once(analysis.file).chain(analysis.functions);
        Self {
            scores: entries.map(|entry| (entry.name, entry.scores)).collect(),
            syntax_error: analysis.syntax_error,
        }
    }
}
