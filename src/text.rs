//! The report as plain text, one line per finding.

use std::fmt::{self, Display, Formatter};

use crate::{
    finding::{Finding, Status},
    report::{Report, Summary},
};

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for path in &self.syntax_errors {
            writeln!(f, "{path}: warning: syntax errors, results may be off")?;
        }
        for finding in &self.findings {
            writeln!(f, "{}", describe(finding, self.show_all))?;
        }
        write!(f, "{}", self.summary)
    }
}

impl Display for Summary {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let Self {
            files,
            functions,
            failed,
            accepted,
        } = self;
        write!(
            f,
            "{files} files, {functions} functions, {failed} over the limit"
        )?;
        if *accepted > 0 {
            write!(f, ", {accepted} accepted by the baseline")?;
        }
        writeln!(f)
    }
}

/// Lists the exceeded metrics, or all of them with `show_all`.
fn describe(finding: &Finding, show_all: bool) -> String {
    let Finding {
        path, line, name, ..
    } = finding;
    let mut text = format!("{path}:{line}: {} {name}", label(finding.status));
    for (metric, measured) in &finding.metrics {
        if measured.exceeded || show_all {
            text += &format!(" {}={}/{}", metric.name(), measured.score, measured.limit);
        }
    }
    text
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Ok => "ok",
        Status::Accepted => "known",
        Status::Failed => "FAIL",
    }
}
