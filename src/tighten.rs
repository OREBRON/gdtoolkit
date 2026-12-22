//! Lets a baseline get stricter, but never looser.

use std::path::{Path, PathBuf};

use anyhow::Result;

use crate::{
    analysis::{Analysis, Entry},
    baseline::{Baseline, Known},
    limits::Limits,
    metric::Scores,
};

impl Baseline {
    /// The baseline in `file` after a new run. An existing one can only get stricter.
    pub fn updated(file: &Path, analyses: &[(Analysis, PathBuf)], limits: &Limits) -> Result<Self> {
        if !file.exists() {
            let mut baseline = Self::new(file)?;
            for (analysis, path) in analyses {
                baseline.record(path, analysis, limits)?;
            }
            return Ok(baseline);
        }
        let mut baseline = Self::load(file)?;
        for (analysis, path) in analyses {
            baseline.tighten(path, analysis, limits)?;
        }
        baseline.forget_deleted();
        Ok(baseline)
    }
}

pub fn over_limit<'a>(
    analysis: &'a Analysis,
    limits: &'a Limits,
) -> impl Iterator<Item = &'a Entry> {
    analysis
        .entries()
        .filter(|entry| limits.exceeded_by(&entry.scores))
}

/// The entries of `old` that still exceed `limits`, at their lowest scores
pub fn tightened(old: &Known, analysis: &Analysis, limits: &Limits) -> Known {
    over_limit(analysis, limits)
        .filter_map(|f| Some((f.name.clone(), lowest(old.get(&f.name)?, &f.scores))))
        .collect()
}

/// A metric without an old score stays unrecorded, so its normal limit applies.
fn lowest(old: &Scores, new: &Scores) -> Scores {
    old.iter()
        .map(|(metric, &score)| (*metric, new.get(metric).map_or(score, |&n| n.min(score))))
        .collect()
}
