use anyhow::Result;
use clap::ValueEnum;
use serde::Serialize;

use crate::{
    finding::SyntaxError,
    limits::Limits,
    report::{Report, Summary},
};

#[derive(Clone, Copy, ValueEnum)]
pub enum Format {
    Text,
    /// One JSON document
    Json,
    /// The summary, then one JSON object per finding, each on its own line
    Jsonl,
}

/// The first line of JSONL output: everything but the findings
#[derive(Serialize)]
struct Head<'a> {
    passed: bool,
    summary: &'a Summary,
    limits: &'a Limits,
    syntax_errors: &'a [SyntaxError],
}

impl Report {
    pub fn render(&self, format: Format) -> Result<String> {
        Ok(match format {
            Format::Text => self.to_string(),
            Format::Json => json_line(self)?,
            Format::Jsonl => self.to_jsonl()?,
        })
    }

    fn to_jsonl(&self) -> Result<String> {
        let mut lines = json_line(&Head {
            passed: self.passed,
            summary: &self.summary,
            limits: &self.limits,
            syntax_errors: &self.syntax_errors,
        })?;
        for finding in &self.findings {
            lines += &json_line(finding)?;
        }
        Ok(lines)
    }
}

fn json_line(value: &impl Serialize) -> Result<String> {
    Ok(serde_json::to_string(value)? + "\n")
}
