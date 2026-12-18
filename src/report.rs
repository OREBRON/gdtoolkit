use std::{
    fmt::{self, Display, Formatter},
    path::Path,
};

use crate::analysis::{Analysis, Function};

pub struct Limits {
    pub cognitive: u32,
    pub cyclomatic: u32,
}

impl Limits {
    fn exceeded_by(&self, function: &Function) -> bool {
        function.cognitive > self.cognitive || function.cyclomatic > self.cyclomatic
    }
}

pub struct Report {
    limits: Limits,
    show_all: bool,
    lines: Vec<String>,
    files: usize,
    functions: usize,
    violations: usize,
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
        }
    }

    pub fn add(&mut self, path: &Path, analysis: &Analysis) {
        self.files += 1;
        if analysis.has_syntax_errors {
            self.lines.push(format!(
                "{}: warning: syntax errors, results may be off",
                path.display()
            ));
        }
        for function in &analysis.functions {
            self.add_function(path, function);
        }
    }

    fn add_function(&mut self, path: &Path, function: &Function) {
        let exceeded = self.limits.exceeded_by(function);
        self.functions += 1;
        self.violations += usize::from(exceeded);
        if exceeded || self.show_all {
            self.lines.push(self.describe(path, function, exceeded));
        }
    }

    fn describe(&self, path: &Path, function: &Function, exceeded: bool) -> String {
        let Function {
            name,
            line,
            cognitive,
            cyclomatic,
        } = function;
        let status = if exceeded { "FAIL" } else { "ok" };
        format!(
            "{}:{line}: {status} {name} cognitive={cognitive}/{} cyclomatic={cyclomatic}/{}",
            path.display(),
            self.limits.cognitive,
            self.limits.cyclomatic,
        )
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
            ..
        } = self;
        writeln!(
            f,
            "{files} files, {functions} functions, {violations} over the limit"
        )
    }
}
