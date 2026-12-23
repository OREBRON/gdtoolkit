//! When the hook takes a snapshot, and when it waits.

mod common;

use common::{function, hook::Game};
use serde_json::{Value, json};

const FINDING: [&str; 1] = ["player.gd:1 dash: cyclomatic 12 (was 6)"];

fn game(name: &str) -> Game {
    Game::new(name, &[("player.gd", &function("dash", 5))])
}

fn make_worse(game: &Game) {
    game.write("player.gd", &function("dash", 11));
}

fn start(game: &Game, source: &str) {
    let mut input = game.input(game.agent.start);
    input["source"] = json!(source);
    assert_eq!(game.tell(&input), None);
}

#[test]
fn a_start_says_nothing_about_old_violations() {
    let broken = "func broken(a)\n\tpass\n";
    let game = Game::new("start-old", &[("a.gd", broken)]);
    make_worse(&game);
    game.start();
    assert_eq!(game.stop(), None);
}

#[test]
fn a_new_start_accepts_what_is_there() {
    for source in ["startup", "resume", "clear", "something new"] {
        let game = game(&format!("start-{}", source.replace(' ', "-")));
        game.start();
        make_worse(&game);
        start(&game, source);
        assert_eq!(game.stop(), None, "{source}");
    }
}

#[test]
fn compacting_keeps_the_snapshot() {
    let game = game("start-compact");
    game.start();
    make_worse(&game);
    start(&game, "compact");
    assert_eq!(game.findings(), FINDING);
}

#[test]
fn compacting_takes_a_missing_snapshot() {
    let game = game("start-compact-first");
    start(&game, "compact");
    make_worse(&game);
    assert_eq!(game.findings(), FINDING);
}

#[test]
fn a_stop_takes_a_missing_snapshot() {
    let game = game("start-missing");
    assert_eq!(game.stop(), None);
    make_worse(&game);
    assert_eq!(game.findings(), FINDING);
}

/// The input of a stop while these kinds of tasks are running
fn stop_during(game: &Game, kinds: &[&str]) -> Value {
    let mut input = game.input(game.agent.stop);
    let task = |kind| json!({"id": "task-1", "type": kind, "status": "running"});
    input["background_tasks"] = kinds.iter().map(task).collect();
    input
}

#[test]
fn the_hook_waits_for_other_agents() {
    let game = game("start-tasks");
    game.start();
    make_worse(&game);
    let snapshot = std::fs::read(game.snapshot()).unwrap();
    for kind in ["subagent", "workflow", "teammate"] {
        let input = stop_during(&game, &["shell", kind]);
        assert_eq!(game.tell(&input), None, "{kind}");
        assert_eq!(std::fs::read(game.snapshot()).unwrap(), snapshot, "{kind}");
    }
    assert_eq!(game.findings(), FINDING);
}

#[test]
fn unfinished_code_does_not_become_the_first_snapshot() {
    let game = game("start-tasks-first");
    let input = stop_during(&game, &["subagent"]);
    assert_eq!(game.tell(&input), None);
    assert!(game.snapshots().is_empty());
}

#[test]
fn the_hook_does_not_wait_for_other_tasks() {
    let game = game("start-shell");
    game.start();
    make_worse(&game);
    let input = stop_during(&game, &["shell", "monitor", "MCP task"]);
    assert!(game.tell(&input).is_some());
}
