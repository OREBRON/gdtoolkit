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
    /// Sorts the findings, worst first, and keeps up to `limit` of them.
    /// Equal ones stay in file order.
    pub fn rank(&mut self, limit: Option<usize>) {
        self.findings
            .sort_by(|a, b| b.severity.total_cmp(&a.severity));
        let total = self.findings.len();
        self.findings.truncate(limit.unwrap_or(total));
        self.summary.shown = self.findings.len();
        self.summary.hidden = total - self.summary.shown;
    }
}
