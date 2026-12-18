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

/// Lists the exceeded metrics, or all of them with `show_all`.
pub fn describe(
    path: &Path,
    function: &Function,
    allowed: &Limits,
    status: &str,
    show_all: bool,
) -> String {
    let Function { name, line, scores } = function;
    let mut text = format!("{}:{line}: {status} {name}", path.display());
    for (metric, score) in scores
        .iter()
        .filter(|(m, s)| show_all || **s > allowed.get(**m))
    {
        text += &format!(" {}={score}/{}", metric.name(), allowed.get(*metric));
    }
    text
}
