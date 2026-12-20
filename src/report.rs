use std::path::Path;

use anyhow::Result;
use serde::Serialize;

use crate::{
    analysis::{Analysis, Entry},
    baseline::Known,
    cli::Format,
    finding::{Finding, Status},
    limits::Limits,
    metric::{Metric, Scores},
    rank,
};

/// The outcome of a run, independent of how it is printed.
#[derive(Serialize)]
pub struct Report {
    pub passed: bool,
    pub summary: Summary,
    pub limits: Limits,
    /// Failures only, or everything with `show_all`
    pub findings: Vec<Finding>,
    /// Files whose scores may be wrong
    pub syntax_errors: Vec<String>,
    #[serde(skip)]
    pub show_all: bool,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub files: usize,
    pub functions: usize,
    pub failed: usize,
    pub accepted: usize,
    /// Findings listed in the report
    pub shown: usize,
    /// Findings left out by the limit
    pub hidden: usize,
}

impl Report {
    pub fn new(limits: Limits, show_all: bool) -> Self {
        Self {
            passed: true,
            summary: Summary::default(),
            limits,
            findings: Vec::new(),
            syntax_errors: Vec::new(),
            show_all,
        }
    }

    pub fn render(&self, format: Format) -> Result<String> {
        Ok(match format {
            Format::Text => self.to_string(),
            Format::Json => serde_json::to_string(self)? + "\n",
        })
    }

    /// Entries in `known` may score as high as recorded there.
    pub fn add(&mut self, path: &Path, analysis: &Analysis, known: &Known) {
        self.summary.files += 1;
        self.summary.functions += analysis.functions.len();
        if analysis.has_syntax_errors {
            self.syntax_errors.push(path.display().to_string());
        }
        for entry in analysis.entries() {
            self.add_entry(path, entry, known.get(&entry.name));
        }
    }

    fn add_entry(&mut self, path: &Path, entry: &Entry, recorded: Option<&Scores>) {
        let allowed = self.limits.relaxed_to(recorded.unwrap_or(&Scores::new()));
        let status = self.judge(entry, &allowed);
        self.passed &= status != Status::Failed;
        self.summary.failed += usize::from(status == Status::Failed);
        self.summary.accepted += usize::from(status == Status::Accepted);
        if status == Status::Failed || self.show_all {
            let finding = self.find(path, entry, &allowed, status);
            self.findings.push(finding);
        }
    }

    fn find(&self, path: &Path, entry: &Entry, allowed: &Limits, status: Status) -> Finding {
        let is_shown = |m: Metric, score| self.show_all || score > allowed.get(m);
        let scores: Scores = entry
            .scores
            .iter()
            .map(|(&metric, &score)| (metric, score))
            .filter(|&(metric, score)| is_shown(metric, score))
            .collect();
        let raised = |m: &Metric| allowed.get(*m) > self.limits.get(*m);
        Finding {
            path: path.display().to_string(),
            line: entry.line,
            name: entry.name.clone(),
            status: self.show_all.then_some(status),
            baseline: scores
                .keys()
                .filter(|m| raised(m))
                .map(|&m| (m, allowed.get(m)))
                .collect(),
            scores,
            severity: rank::severity(&entry.scores, &self.limits),
        }
    }

    fn judge(&self, entry: &Entry, allowed: &Limits) -> Status {
        if allowed.exceeded_by(&entry.scores) {
            Status::Failed
        } else if self.limits.exceeded_by(&entry.scores) {
            Status::Accepted
        } else {
            Status::Ok
        }
    }
}
