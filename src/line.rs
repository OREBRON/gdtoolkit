//! The text of a single report line.

use std::path::Path;

use crate::{analysis::Function, limits::Limits};

pub fn status(failed: bool, accepted: bool) -> &'static str {
    match (failed, accepted) {
        (true, _) => "FAIL",
        (_, true) => "known",
        _ => "ok",
    }
}

pub fn describe(path: &Path, function: &Function, allowed: Limits, status: &str) -> String {
    format!(
        "{}:{}: {status} {} cognitive={}/{} cyclomatic={}/{}",
        path.display(),
        function.line,
        function.name,
        function.cognitive,
        allowed.cognitive,
        function.cyclomatic,
        allowed.cyclomatic,
    )
}
