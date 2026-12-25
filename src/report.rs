use std::path::Path;

use serde::Serialize;

use crate::{
    analysis::Analysis,
    baseline::Known,
    finding::{Finding, SyntaxError},
    limits::Limits,
    old::Old,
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
    pub syntax_errors: Vec<SyntaxError>,
    #[serde(skip)]
    pub show_all: bool,
    /// Whether the findings say where their scores come from
    #[serde(skip)]
    pub explain: bool,
}

#[derive(Default, Serialize)]
pub struct Summary {
    pub files: usize,
    /// Files left out because they are the same as in the base; only set with a base
    #[serde(skip_serializing_if = "Option::is_none")]
    pub unchanged: Option<usize>,
    pub functions: usize,
    pub failed: usize,
    pub accepted: usize,
    /// Findings listed in the report
    pub shown: usize,
    /// Findings left out by the limit
    pub hidden: usize,
    pub skipped_addons: usize,
    pub excluded: usize,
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
            explain: false,
        }
    }

    /// For the files that differ from a base
    pub fn of_changes(limits: Limits, show_all: bool) -> Self {
        let mut report = Self::new(limits, show_all);
        report.summary.unchanged = Some(0);
        report
    }

    /// Counts a file that is the same as in the base.
    pub fn skip_unchanged(&mut self) {
        *self.summary.unchanged.get_or_insert_default() += 1;
    }

    /// Adds a file that differs from its base version. Only one of the two gets a warning.
    pub fn add_changed(&mut self, path: &Path, analysis: &Analysis, old: &Old) {
        if analysis.syntax_error.is_none() {
            self.warn(path, old.syntax_error, true);
        }
        self.add(path, analysis, &old.scores);
    }

    /// Entries in `known` may score as high as recorded there.
    pub fn add(&mut self, path: &Path, analysis: &Analysis, known: &Known) {
        self.summary.files += 1;
        self.summary.functions += analysis.functions.len();
        self.warn(path, analysis.syntax_error, false);
        for entry in analysis.entries() {
            self.judge(path, entry, known.get(&entry.name));
        }
    }

    fn warn(&mut self, path: &Path, line: Option<usize>, in_base: bool) {
        self.syntax_errors.extend(line.map(|line| SyntaxError {
            path: path.display().to_string(),
            line,
            in_base,
        }));
    }
}
