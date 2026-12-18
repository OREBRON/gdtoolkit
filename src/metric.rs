use std::collections::BTreeMap;

use serde::{Deserialize, Serialize};

/// Everything that is measured, in the order it is reported.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Serialize, Deserialize)]
#[serde(rename_all = "kebab-case")]
pub enum Metric {
    Cognitive,
    Cyclomatic,
}

pub type Scores = BTreeMap<Metric, u32>;

impl Metric {
    pub const ALL: [Self; 2] = [Self::Cognitive, Self::Cyclomatic];

    pub fn name(self) -> &'static str {
        match self {
            Self::Cognitive => "cognitive",
            Self::Cyclomatic => "cyclomatic",
        }
    }

    pub fn default_limit(self) -> u32 {
        match self {
            Self::Cognitive => 15,
            Self::Cyclomatic => 10,
        }
    }
}
