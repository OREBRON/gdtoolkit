//! `gdtoolkit hook run`: what happens when an agent starts or stops.

use std::io;

use anyhow::{Context, Result};
use clap::Parser;
use serde::Serialize;

use crate::{
    cli::Cli,
    hook::{
        compare::compare,
        input::{self, Event, Input},
        project,
        reason::reason,
        snapshot::Snapshot,
        store::Store,
    },
    setup::Setup,
};

/// Sends the agent back to work.
#[derive(Serialize)]
struct Answer {
    decision: &'static str,
    reason: String,
}

pub async fn run() -> Result<()> {
    let json = io::read_to_string(io::stdin()).context("cannot read stdin")?;
    let Some((event, input)) = input::read(&json)? else {
        return Ok(());
    };
    let Some(project) = project::enter(&input.cwd)? else {
        return Ok(());
    };
    let store = Store::new(&input.session_id, &project)?;
    match event {
        Event::SessionStart => start(&input, &store).await,
        Event::Stop => stop(&input, &store).await,
    }
}

async fn start(input: &Input, store: &Store) -> Result<()> {
    if !input.is_compacted() || store.load().is_none() {
        take_snapshot(store).await?;
    }
    store.clean_up();
    Ok(())
}

async fn stop(input: &Input, store: &Store) -> Result<()> {
    // The code of the others is not finished. The agent stops again after them.
    if input.has_workers() {
        return Ok(());
    }
    let Some(before) = store.load() else {
        return take_snapshot(store).await;
    };
    let (mut changes, mut now) = compare(&setup().await?, &before)?;
    let mut reason = reason(&mut changes);
    // Never send the agent back twice in a row, or it could go on forever. Another hook may have
    // done it the first time, though.
    let is_enough = input.is_sent_back() && before.has_sent_back;
    if is_enough {
        now.postpone(&before, &changes);
        reason = None;
    }
    now.has_sent_back = is_enough || reason.is_some();
    // Before the answer: without the new snapshot, every turn would report the same again.
    store.save(&now)?;
    if let Some(reason) = reason {
        let decision = "block";
        println!("{}", serde_json::to_string(&Answer { decision, reason })?);
    }
    Ok(())
}

async fn take_snapshot(store: &Store) -> Result<()> {
    let (_, now) = compare(&setup().await?, &Snapshot::default())?;
    store.save(&now)
}

/// The same as for `gdtoolkit` without arguments
async fn setup() -> Result<Setup> {
    Setup::load(&Cli::try_parse_from(["gdtoolkit"])?).await
}
