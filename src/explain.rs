//! The text for `--explain`: where the points of a finding come from.

use std::fmt::{self, Formatter};

use crate::{
    metric::Metric,
    step::{Step, Steps, total},
};

/// Writes one or more indented lines for each metric.
pub fn write(f: &mut Formatter<'_>, steps: &Steps) -> fmt::Result {
    for (metric, steps) in steps.iter().filter(|(_, steps)| !steps.is_empty()) {
        write!(f, "\n  {}:", metric.name())?;
        match metric {
            // Every step costs 1, so the kinds say more than the lines.
            Metric::Cyclomatic => write!(f, " {}", kinds(steps))?,
            Metric::Nesting => write!(f, " {}", chain(steps))?,
            _ => by_line(f, steps)?,
        }
    }
    Ok(())
}

/// `42 +4 if (nested 2), and`
fn by_line(f: &mut Formatter<'_>, steps: &[Step]) -> fmt::Result {
    for steps in steps.chunk_by(|a, b| a.line == b.line) {
        let kinds: Vec<_> = steps.iter().map(describe).collect();
        let (line, cost) = (steps[0].line, total(steps));
        write!(f, "\n    {line} +{cost} {}", kinds.join(", "))?;
    }
    Ok(())
}

fn describe(step: &Step) -> String {
    match step.nested {
        0 => step.kind.to_owned(),
        nested => format!("{} (nested {nested})", step.kind),
    }
}

/// `6 if, 3 and, 1 function`
fn kinds(steps: &[Step]) -> String {
    let mut counts: Vec<(&str, usize)> = Vec::new();
    for step in steps {
        match counts.iter_mut().find(|(kind, _)| *kind == step.kind) {
            Some((_, count)) => *count += 1,
            None => counts.push((step.kind, 1)),
        }
    }
    counts.sort_by_key(|&(_, count)| std::cmp::Reverse(count));
    let counts = counts.iter().map(|(kind, count)| format!("{count} {kind}"));
    counts.collect::<Vec<_>>().join(", ")
}

/// `38 if > 41 for > 42 if`
fn chain(steps: &[Step]) -> String {
    let blocks = steps
        .iter()
        .map(|step| format!("{} {}", step.line, step.kind));
    blocks.collect::<Vec<_>>().join(" > ")
}
