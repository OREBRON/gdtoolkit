//! Lets a baseline get stricter, but never looser.

use crate::{
    analysis::{Analysis, Entry},
    baseline::Known,
    limits::Limits,
    metric::Scores,
};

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
