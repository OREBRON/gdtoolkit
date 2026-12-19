use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Everything that is measured, in the order it is reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Metric {
    Cognitive,
    Cyclomatic,
    /// Lines of code, without blank lines and comments
    FunctionLines,
    /// Declared parameters
    Parameters,
    /// Blocks inside blocks: `if`, loops, `match`/`switch` and lambdas
    Nesting,
    /// Lines of code of the whole file
    FileLines,
}

pub type Scores = BTreeMap<Metric, u32>;

impl Metric {
    pub const ALL: [Self; 6] = [
        Self::Cognitive,
        Self::Cyclomatic,
        Self::FunctionLines,
        Self::Parameters,
        Self::Nesting,
        Self::FileLines,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cognitive => "cognitive",
            Self::Cyclomatic => "cyclomatic",
            Self::FunctionLines => "function-lines",
            Self::Parameters => "parameters",
            Self::Nesting => "nesting",
            Self::FileLines => "file-lines",
        }
    }

    pub fn default_limit(self) -> u32 {
        match self {
            Self::Cognitive => 15,
            Self::Cyclomatic => 10,
            Self::FunctionLines => 50,
            Self::Parameters => 5,
            Self::Nesting => 4,
            Self::FileLines => 500,
        }
    }
}
