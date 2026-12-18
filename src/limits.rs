use serde::{Deserialize, Serialize};

use crate::analysis::Function;

/// The highest complexity a function may have.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Limits {
    pub cognitive: u32,
    pub cyclomatic: u32,
}

impl Limits {
    /// The tightest limits that `function` still meets.
    pub fn reached_by(function: &Function) -> Self {
        Self {
            cognitive: function.cognitive,
            cyclomatic: function.cyclomatic,
        }
    }

    pub fn exceeded_by(&self, function: &Function) -> bool {
        function.cognitive > self.cognitive || function.cyclomatic > self.cyclomatic
    }

    /// The looser of both limits, metric by metric.
    pub fn relaxed_to(self, other: Self) -> Self {
        Self {
            cognitive: self.cognitive.max(other.cognitive),
            cyclomatic: self.cyclomatic.max(other.cyclomatic),
        }
    }
}
