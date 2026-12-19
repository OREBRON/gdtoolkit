use std::{
    fmt::{self, Display, Formatter},
    path::Path,
};

use crate::{
    analysis::{Analysis, Entry},
    baseline::Known,
    limits::Limits,
    line,
    metric::Scores,
};

pub struct Report {
    limits: Limits,
    show_all: bool,
    lines: Vec<String>,
    files: usize,
    functions: usize,
    violations: usize,
    accepted: usize,
}

impl Report {
    pub fn new(limits: Limits, show_all: bool) -> Self {
        Self {
            limits,
            show_all,
            lines: Vec::new(),
            files: 0,
            functions: 0,
            violations: 0,
            accepted: 0,
        }
    }

    /// Entries in `known` may be as complex as recorded there.
    pub fn add(&mut self, path: &Path, analysis: &Analysis, known: &Known) {
        self.files += 1;
        self.functions += analysis.functions.len();
        if analysis.has_syntax_errors {
            self.lines.push(format!(
                "{}: warning: syntax errors, results may be off",
                path.display()
            ));
        }
        for entry in analysis.entries() {
            let recorded = known.get(&entry.name);
            self.add_entry(path, entry, recorded);
        }
    }

    fn add_entry(&mut self, path: &Path, entry: &Entry, recorded: Option<&Scores>) {
        let allowed = self.limits.relaxed_to(recorded.unwrap_or(&Scores::new()));
        let failed = allowed.exceeded_by(&entry.scores);
        let accepted = !failed && self.limits.exceeded_by(&entry.scores);
        self.violations += usize::from(failed);
        self.accepted += usize::from(accepted);
        if failed || self.show_all {
            let status = line::status(failed, accepted);
            self.lines
                .push(line::describe(path, entry, &allowed, status, self.show_all));
        }
    }

    pub fn passed(&self) -> bool {
        self.violations == 0
    }
}

impl Display for Report {
    fn fmt(&self, f: &mut Formatter<'_>) -> fmt::Result {
        for line in &self.lines {
            writeln!(f, "{line}")?;
        }
        let Self {
            files,
            functions,
            violations,
            accepted,
            ..
        } = self;
        write!(
            f,
            "{files} files, {functions} functions, {violations} over the limit"
        )?;
        if *accepted > 0 {
            write!(f, ", {accepted} accepted by the baseline")?;
        }
        writeln!(f)
    }
}
