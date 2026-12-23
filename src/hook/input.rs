//! What the agents tell the hook.

use std::path::PathBuf;

use anyhow::{Context, Result};
use serde::Deserialize;
use serde_json::Value;

/// Background tasks that change code on their own
const WORKERS: [&str; 3] = ["subagent", "workflow", "teammate"];

const INVALID: &str = "invalid input; the agents start `hook run` and send it JSON on stdin";

pub enum Event {
    SessionStart,
    Stop,
}

/// The fields are optional where the agents differ.
#[derive(Deserialize)]
pub struct Input {
    pub session_id: String,
    pub cwd: PathBuf,
    stop_hook_active: Option<bool>,
    source: Option<String>,
    background_tasks: Option<Value>,
}

/// Returns `None` for an event that does not matter here, whatever its other fields are.
pub fn read(json: &str) -> Result<Option<(Event, Input)>> {
    let input: Value = serde_json::from_str(json).context(INVALID)?;
    let name = input["hook_event_name"].as_str();
    let event = match name.context("no `hook_event_name`").context(INVALID)? {
        "SessionStart" => Event::SessionStart,
        "Stop" => Event::Stop,
        _ => return Ok(None),
    };
    let input = serde_json::from_value(input).context(INVALID)?;
    Ok(Some((event, input)))
}

impl Input {
    /// Whether the agent is only here because the hook sent it back
    pub fn is_sent_back(&self) -> bool {
        self.stop_hook_active == Some(true)
    }

    /// Whether the session only got a shorter context, so that the agent goes on with its work
    pub fn is_compacted(&self) -> bool {
        self.source.as_deref() == Some("compact")
    }

    /// Whether somebody else is still changing code for the agent
    pub fn has_workers(&self) -> bool {
        let tasks = self.background_tasks.as_ref().and_then(Value::as_array);
        let is_worker = |task: &Value| WORKERS.iter().any(|&kind| task["type"] == kind);
        tasks.is_some_and(|tasks| tasks.iter().any(is_worker))
    }
}
