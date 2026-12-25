//! The report as plain text: verdict and limits first, then one line per finding.

use std::fmt::{self, Display, Formatter};

use crate::{
    explain,
    finding::{Finding, Status, SyntaxError},
    limits::Limits,
    metric::Metric,
    report::{Report, Summary},
};

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.verdict(), self.summary)?;
        if !self.syntax_errors.is_empty() {
            let files = self.syntax_errors.len();
            write!(f, " {files} not fully measured, see WARNING.")?;
        }
        writeln!(f)?;
        writeln!(f, "{}", self.limits)?;
        for error in &self.syntax_errors {
            writeln!(f, "{error}")?;
        }
        for finding in &self.findings {
            writeln!(f, "{finding}")?;
        }
        Ok(())
    }
}

impl Report {
    /// Unread code never passes, but it may be valid, so it does not fail either.
    fn verdict(&self) -> &'static str {
        match (self.passed, self.syntax_errors.is_empty()) {
            (false, _) => "FAIL",
            (true, false) => "INCOMPLETE",
            (true, true) => "PASS",
        }
    }
}

impl Display for Limits {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let limits = Metric::ALL.map(|m| format!("{} {}", m.name(), self.get(m)));
        write!(f, "Limits: {}", limits.join(", "))
    }
}

impl Display for SyntaxError {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let warning = if self.in_base {
            "syntax of the base version not understood, old scores may be wrong"
        } else {
            "syntax not understood, scores of this file may be wrong"
        };
        write!(f, "{}:{} WARNING: {warning}", self.path, self.line)
    }
}

impl Display for Summary {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        let (reference, files) = match self.unchanged {
            Some(_) => ("base", "changed files"),
            None => ("baseline", "files"),
        };
        write!(f, "{} over the limit", self.failed)?;
        if self.accepted > 0 {
            write!(f, ", {} accepted by the {reference},", self.accepted)?;
        }
        write!(f, " in {} {files}.", self.files)?;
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
        write!(f, "{path}:{line} {status}{name}: {}", scores.join(", "))?;
        let steps = self.explain.as_ref();
        steps.map_or(Ok(()), |steps| explain::write(f, steps))
    }
}

impl Finding {
    fn describe(&self, metric: Metric, score: u32) -> String {
        let raised = self.baseline.get(&metric);
        let raised = raised.map(|limit| format!(" (baseline {limit})"));
        let before = self.base.get(&metric).map(|old| format!(" (was {old})"));
        let note = raised.or(before).unwrap_or_default();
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
