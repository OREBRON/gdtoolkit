use serde::Serialize;

use crate::{metric::Scores, step::Steps};

/// The verdict on one file or function
#[derive(Serialize)]
pub struct Finding {
    pub path: String,
    pub line: usize,
    pub name: String,
    /// Left out unless everything is listed, because all findings are failures then
    #[serde(skip_serializing_if = "Option::is_none")]
    pub status: Option<Status>,
    #[serde(flatten)]
    pub scores: Scores,
    /// The limits that the baseline raised for this entry
    #[serde(skip_serializing_if = "Scores::is_empty")]
    pub baseline: Scores,
    /// The scores in the base, where they were different
    #[serde(skip_serializing_if = "Scores::is_empty")]
    pub base: Scores,
    /// Where the scores come from, if somebody asked for it
    #[serde(skip_serializing_if = "Option::is_none")]
    pub explain: Option<Steps>,
    #[serde(skip)]
    pub severity: f64,
}

/// Where a file could not be read, so that its scores may be wrong
#[derive(Serialize)]
pub struct SyntaxError {
    pub path: String,
    pub line: usize,
    /// It is the base version that could not be read, and `line` is a line of that version
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub in_base: bool,
}

#[derive(Clone, Copy, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Status {
    Ok,
    /// Over the normal limit, but no worse than the baseline or the base
    Accepted,
    Failed,
}
