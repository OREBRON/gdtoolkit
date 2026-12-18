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

pub fn describe(path: &Path, function: &Function, allowed: &Limits, status: &str) -> String {
    let Function { name, line, scores } = function;
    let mut text = format!("{}:{line}: {status} {name}", path.display());
    for (metric, score) in scores {
        text += &format!(" {}={score}/{}", metric.name(), allowed.get(*metric));
    }
    text
}
