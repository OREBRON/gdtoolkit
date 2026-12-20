//! The report as plain text: one self-contained line per finding, the verdict last.

use std::fmt::{self, Display, Formatter};

use crate::{
    finding::{Finding, Status},
    metric::Metric,
    report::Report,
};

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for path in &self.syntax_errors {
            writeln!(f, "{path}: WARNING: syntax errors, scores may be wrong")?;
        }
        for finding in &self.findings {
            writeln!(f, "{}", self.describe(finding))?;
        }
        let verdict = if self.passed { "PASS" } else { "FAIL" };
        let summary = &self.summary;
        writeln!(
            f,
            "RESULT: {verdict}: {} over the limit, {} accepted by the baseline, {} functions in {} files",
            summary.failed, summary.accepted, summary.functions, summary.files
        )
    }
}

impl Report {
    fn describe(&self, finding: &Finding) -> String {
        let Finding {
            path, line, name, ..
        } = finding;
        let scores: Vec<_> = finding
            .scores
            .iter()
            .map(|(metric, score)| self.describe_score(finding, *metric, *score))
            .collect();
        let status = label(finding.status);
        format!("{path}:{line}: {status} {name}: {}", scores.join(", "))
    }

    fn describe_score(&self, finding: &Finding, metric: Metric, score: u32) -> String {
        let limit = match finding.baseline.get(&metric) {
            Some(raised) => format!("baseline limit {raised}"),
            None => format!("limit {}", self.limits.get(metric)),
        };
        format!("{} {score} ({limit})", metric.name())
    }
}

fn label(status: Option<Status>) -> &'static str {
    match status {
        Some(Status::Ok) => "OK",
        Some(Status::Accepted) => "ACCEPTED",
        Some(Status::Failed) | None => "FAIL",
    }
}
