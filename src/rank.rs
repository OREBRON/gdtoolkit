//! Puts the findings that need attention most at the top.

use crate::{limits::Limits, metric::Scores, report::Report};

/// How many times over its limit the worst score is
pub fn severity(scores: &Scores, limits: &Limits) -> f64 {
    scores
        .iter()
        .map(|(metric, score)| f64::from(*score) / f64::from(limits.get(*metric).max(1)))
        .fold(0.0, f64::max)
}

impl Report {
    /// Sorts the findings, worst first. Equal ones stay in file order.
    pub fn rank(&mut self) {
        self.findings
            .sort_by(|a, b| b.severity.total_cmp(&a.severity));
    }
}
