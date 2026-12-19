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
}

pub type Scores = BTreeMap<Metric, u32>;

impl Metric {
    pub const ALL: [Self; 5] = [
        Self::Cognitive,
        Self::Cyclomatic,
        Self::FunctionLines,
        Self::Parameters,
        Self::Nesting,
    ];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cognitive => "cognitive",
            Self::Cyclomatic => "cyclomatic",
            Self::FunctionLines => "function-lines",
            Self::Parameters => "parameters",
            Self::Nesting => "nesting",
        }
    }

    pub fn default_limit(self) -> u32 {
        match self {
            Self::Cognitive => 15,
            Self::Cyclomatic => 10,
            Self::FunctionLines => 50,
            Self::Parameters => 5,
            Self::Nesting => 4,
        }
    }
}
