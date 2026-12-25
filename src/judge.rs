//! The verdict on each file and function.

use std::path::Path;

use crate::{
    analysis::Entry,
    finding::{Finding, Status},
    limits::Limits,
    metric::{Metric, Scores},
    rank,
    report::Report,
};

impl Report {
    /// The entry may score as high as in `known`.
    pub(crate) fn judge(&mut self, path: &Path, entry: &Entry, known: Option<&Scores>) {
        let nothing = Scores::new();
        let known = known.unwrap_or(&nothing);
        let allowed = self.limits.relaxed_to(known);
        let status = self.status(entry, &allowed);
        self.passed &= status != Status::Failed;
        self.summary.failed += usize::from(status == Status::Failed);
        self.summary.accepted += usize::from(status == Status::Accepted);
        if status != Status::Failed && !self.show_all {
            return;
        }
        let is_shown = |m: Metric, score| self.show_all || score > allowed.get(m);
        let scores = select(&entry.scores, is_shown);
        let (baseline, base) = self.compared(&scores, known);
        let mut steps = self.explain.then(|| entry.steps.clone());
        if let Some(steps) = &mut steps {
            steps.retain(|metric, _| scores.contains_key(metric));
        }
        self.findings.push(Finding {
            path: path.display().to_string(),
            line: entry.line,
            name: entry.name.clone(),
            status: self.show_all.then_some(status),
            scores,
            baseline,
            base,
            explain: steps,
            severity: rank::severity(&entry.scores, &self.limits),
        });
    }

    fn status(&self, entry: &Entry, allowed: &Limits) -> Status {
        if allowed.exceeded_by(&entry.scores) {
            Status::Failed
        } else if self.limits.exceeded_by(&entry.scores) {
            Status::Accepted
        } else {
            Status::Ok
        }
    }

    /// What a finding tells about the known scores: the limits raised by a baseline, or the
    /// scores that were different in the base.
    fn compared(&self, scores: &Scores, known: &Scores) -> (Scores, Scores) {
        if self.summary.unchanged.is_none() {
            let is_raised = |m, limit| scores.contains_key(&m) && limit > self.limits.get(m);
            return (select(known, is_raised), Scores::new());
        }
        let is_different = |m, old| scores.get(&m).is_some_and(|&score| score != old);
        (Scores::new(), select(known, is_different))
    }
}

fn select(scores: &Scores, is_wanted: impl Fn(Metric, u32) -> bool) -> Scores {
    let scores = scores.iter().map(|(&metric, &score)| (metric, score));
    scores.filter(|&(m, score)| is_wanted(m, score)).collect()
}
