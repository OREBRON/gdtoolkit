use std::{
    fmt::{self, Display, Formatter},
    path::Path,
};

use crate::{
    analysis::{Analysis, Function},
    baseline::Known,
    limits::Limits,
    line,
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

    /// Functions in `known` may be as complex as recorded there.
    pub fn add(&mut self, path: &Path, analysis: &Analysis, known: &Known) {
        self.files += 1;
        if analysis.has_syntax_errors {
            self.lines.push(format!(
                "{}: warning: syntax errors, results may be off",
                path.display()
            ));
        }
        for function in &analysis.functions {
            let recorded = known.get(&function.name);
            self.add_function(path, function, recorded.copied());
        }
    }

    fn add_function(&mut self, path: &Path, function: &Function, recorded: Option<Limits>) {
        let allowed = recorded.map_or(self.limits, |r| self.limits.relaxed_to(r));
        let failed = allowed.exceeded_by(function);
        let accepted = !failed && self.limits.exceeded_by(function);
        self.functions += 1;
        self.violations += usize::from(failed);
        self.accepted += usize::from(accepted);
        if failed || self.show_all {
            let status = line::status(failed, accepted);
            self.lines
                .push(line::describe(path, function, allowed, status));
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
