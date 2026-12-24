//! What the agent is told when it is sent back.

use std::fmt::Display;

use crate::hook::compare::Changes;

/// Codex cuts long messages, and the end of this one matters.
const MAX_SHOWN: usize = 20;

const SIMPLIFY: &str = "If you wrote this, simplify it now without changing what it does; \
    `gdtoolkit --help-llm` explains how. If that would make the code worse, or the change is not \
    yours, leave it and tell the user. ";

const ONCE: &str = "This is reported only once.";

const LOOK: &str = "Look for a mistake in the line of each WARNING and the one above it. Valid \
    code can cause it too; then leave it.";

/// Returns `None` if there is nothing that the agent should look at.
pub fn reason(changes: &mut Changes) -> Option<String> {
    let Changes { report, broken } = changes;
    if report.passed {
        // An older mistake only matters where it makes a finding doubtful.
        let warnings = &mut report.syntax_errors;
        warnings.retain(|warning| broken.contains(&warning.path));
    }
    let headline = match (report.summary.failed, broken.len()) {
        (0, 0) => return None,
        (0, 1) => "1 file could not be fully measured.".to_owned(),
        (0, files) => format!("{files} files could not be fully measured."),
        (1, _) => over_limit("1 function or file is"),
        (count, _) => over_limit(&format!("{count} functions or files are")),
    };
    report.rank(None);
    let mut lines = vec![format!("gdtoolkit: {headline}"), report.limits.to_string()];
    lines.extend(shortened(&report.syntax_errors));
    lines.extend(shortened(&report.findings));
    let advice = if report.passed { "" } else { SIMPLIFY };
    lines.push(format!("{advice}{ONCE}"));
    if !broken.is_empty() {
        lines.push(LOOK.to_owned());
    }
    Some(lines.join("\n"))
}

fn over_limit(what: &str) -> String {
    format!("{what} over a limit and new or worse than before this turn.")
}

/// One line for each of the first items, then how many are left out
fn shortened(items: &[impl Display]) -> Vec<String> {
    let note = match items.len().saturating_sub(MAX_SHOWN) {
        0 => None,
        1 => Some("1 more is not shown.".to_owned()),
        hidden => Some(format!("{hidden} more are not shown.")),
    };
    let shown = items.iter().take(MAX_SHOWN).map(ToString::to_string);
    shown.chain(note).collect()
}
