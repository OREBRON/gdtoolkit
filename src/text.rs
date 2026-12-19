//! The report as plain text: one self-contained line per finding, the verdict last.

use std::fmt::{self, Display, Formatter};

use crate::{
    finding::{Finding, Measured, Status},
    limits::Limits,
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
    /// Lists the exceeded metrics, or all of them with `show_all`.
    fn describe(&self, finding: &Finding) -> String {
        let Finding {
            path, line, name, ..
        } = finding;
        let scores: Vec<_> = finding
            .metrics
            .iter()
            .filter(|(_, measured)| measured.exceeded || self.show_all)
            .map(|(metric, measured)| describe_score(*metric, measured, &self.limits))
            .collect();
        let status = label(finding.status);
        format!("{path}:{line}: {status} {name}: {}", scores.join(", "))
    }
}

fn describe_score(metric: Metric, measured: &Measured, limits: &Limits) -> String {
    let Measured { score, limit, .. } = measured;
    let source = if *limit > limits.get(metric) {
        "baseline limit"
    } else {
        "limit"
    };
    format!("{} {score} ({source} {limit})", metric.name())
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Ok => "OK",
        Status::Accepted => "ACCEPTED",
        Status::Failed => "FAIL",
    }
}
