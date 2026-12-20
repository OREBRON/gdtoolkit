//! The report as plain text: verdict and limits first, then one line per finding.

use std::fmt::{self, Display, Formatter};

use crate::{
    finding::{Finding, Status},
    metric::Metric,
    report::{Report, Summary},
};

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let verdict = if self.passed { "PASS" } else { "FAIL" };
        writeln!(f, "{verdict}: {}", self.summary)?;
        let limits = Metric::ALL.map(|m| format!("{} {}", m.name(), self.limits.get(m)));
        writeln!(f, "Limits: {}", limits.join(", "))?;
        for path in &self.syntax_errors {
            writeln!(f, "{path}: WARNING: syntax errors, scores may be wrong")?;
        }
        for finding in &self.findings {
            writeln!(f, "{finding}")?;
        }
        Ok(())
    }
}

impl Display for Summary {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{} over the limit", self.failed)?;
        if self.accepted > 0 {
            write!(f, ", {} accepted by the baseline,", self.accepted)?;
        }
        write!(f, " in {} files.", self.files)?;
        if self.skipped_addons > 0 {
            let skipped = self.skipped_addons;
            write!(f, " Skipped {skipped} in addons/; use --include-addons.")?;
        }
        if self.excluded > 0 {
            write!(f, " Excluded {} by pattern.", self.excluded)?;
        }
        if self.hidden > 0 {
            let shown = self.shown;
            write!(
                f,
                " Showing the {shown} worst; use --limit 0 for all, or pass a path."
            )?;
        }
        Ok(())
    }
}

impl Display for Finding {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let status = self.status.map_or("", label);
        let scores: Vec<_> = self
            .scores
            .iter()
            .map(|(metric, score)| self.describe(*metric, *score))
            .collect();
        let Self {
            path, line, name, ..
        } = self;
        write!(f, "{path}:{line} {status}{name}: {}", scores.join(", "))
    }
}

impl Finding {
    fn describe(&self, metric: Metric, score: u32) -> String {
        let raised = self.baseline.get(&metric);
        let note = raised.map_or(String::new(), |limit| format!(" (baseline {limit})"));
        format!("{} {score}{note}", metric.name())
    }
}

fn label(status: Status) -> &'static str {
    match status {
        Status::Ok => "OK ",
        Status::Accepted => "ACCEPTED ",
        Status::Failed => "FAIL ",
    }
}
