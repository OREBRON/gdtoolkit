use serde::Serialize;

use crate::metric::{Metric, Scores};

/// The highest score allowed for each metric.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
pub struct Limits(Scores);

impl Limits {
    pub fn new(scores: Scores) -> Self {
        Self(scores)
    }

    pub fn get(&self, metric: Metric) -> u32 {
        self.0.get(&metric).copied().unwrap_or(u32::MAX)
    }

    pub fn exceeded_by(&self, scores: &Scores) -> bool {
        scores
            .iter()
            .any(|(metric, score)| *score > self.get(*metric))
    }

    /// Raises each limit to the given score where that is higher.
    pub fn relaxed_to(&self, scores: &Scores) -> Self {
        let mut relaxed = self.clone();
        for (metric, limit) in &mut relaxed.0 {
            *limit = scores.get(metric).copied().unwrap_or(0).max(*limit);
        }
        relaxed
    }
}
