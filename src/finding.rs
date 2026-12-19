use std::{collections::BTreeMap, path::Path};

use serde::Serialize;

use crate::{analysis::Entry, limits::Limits, metric::Metric};

/// The verdict on one file or function
#[derive(Serialize)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub name: String,
    pub status: Status,
    pub metrics: BTreeMap<Metric, Measured>,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    /// Over the normal limit, but no worse than the baseline
    Accepted,
    Failed,
}

#[derive(Serialize)]
pub struct Measured {
    pub score: u32,
    pub limit: u32,
    pub exceeded: bool,
}

impl Finding {
    pub fn new(path: &Path, entry: &Entry, allowed: &Limits, status: Status) -> Self {
        let measured = |(&metric, &score)| {
            let limit = allowed.get(metric);
            let exceeded = score > limit;
            (
                metric,
                Measured {
                    score,
                    limit,
                    exceeded,
                },
            )
        };
        Self {
            path: path.display().to_string(),
            line: entry.line,
            name: entry.name.clone(),
            status,
            metrics: entry.scores.iter().map(measured).collect(),
        }
    }
}
