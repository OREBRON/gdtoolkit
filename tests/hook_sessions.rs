//! Where the snapshots are, and which session they belong to.

mod common;

use std::fs;

use common::{
    function,
    hook::{Game, date_back, findings},
};
use serde_json::{Value, json};

fn game(name: &str) -> Game {
    Game::new(name, &[("player.gd", &function("dash", 5))])
}

/// Changes the session of an input of the agent.
fn input(game: &Game, sample: &str, session: &str) -> Value {
    let mut input = game.input(sample);
    input["session_id"] = json!(session);
    input
}

fn start(game: &Game, session: &str) {
    assert_eq!(game.tell(&input(game, game.agent.start, session)), None);
}

fn stop(game: &Game, session: &str) -> Vec<String> {
    let reason = game.tell(&input(game, game.agent.stop, session));
    findings(&reason.unwrap_or_default())
}

#[test]
fn a_session_has_one_compact_file_in_the_cache_folder() {
    let game = game("sessions-file");
    game.start();
    game.write("player.gd", &function("dash", 6));
    assert_eq!(game.stop(), None);
    let snapshot = fs::read_to_string(game.snapshot()).unwrap();
    let json: Value = serde_json::from_str(&snapshot).unwrap();
    assert_eq!(snapshot.trim_end().len(), json.to_string().len(), "compact");
}

#[cfg(target_os = "linux")]
#[test]
fn the_cache_folder_of_the_home_folder_is_the_default() {
    let mut game = game("sessions-home");
    game.has_xdg_cache = false;
    game.start();
    let sessions = game.home.join(".cache/gdtoolkit/sessions");
    assert_eq!(game.snapshot().parent(), Some(&*sessions));
}

/// `Game` checks that nothing appears outside the folder for the snapshots.
#[test]
fn every_id_is_a_session_of_its_own() {
    let game = game("sessions-ids");
    let long = "x".repeat(5000);
    let ids = [
        "../../x", "..", "/x", "a/b", "a\\b", "a_b", "a:b", "A_B", "ü", "NUL", "a\0b", &long,
    ];
    for (number, id) in ids.iter().enumerate() {
        start(&game, id);
        assert_eq!(game.snapshots().len(), number + 1, "{id}");
    }
    game.write("player.gd", &function("dash", 11));
    for id in ids {
        let expected = ["player.gd:1 dash: cyclomatic 12 (was 6)"];
        assert_eq!(stop(&game, id), expected, "{id}");
    }
    assert_eq!(game.snapshots().len(), ids.len());
}

#[test]
fn two_sessions_do_not_share_a_snapshot() {
    let game = game("sessions-two");
    start(&game, "one");
    game.write("player.gd", &function("dash", 11));
    start(&game, "two");
    game.write("player.gd", &function("dash", 12));
    let expected = ["player.gd:1 dash: cyclomatic 13 (was 12)"];
    assert_eq!(stop(&game, "two"), expected);
    let expected = ["player.gd:1 dash: cyclomatic 13 (was 6)"];
    assert_eq!(stop(&game, "one"), expected);
}

#[test]
fn a_session_has_a_snapshot_for_every_project_folder() {
    let game = game("sessions-projects");
    let other = game.root.join("worktree");
    fs::create_dir_all(other.join(".git")).unwrap();
    fs::write(other.join("player.gd"), function("dash", 11)).unwrap();
    game.start();
    let mut there = game.input(game.agent.stop);
    there["cwd"] = json!(other);
    assert_eq!(game.tell(&there), None, "the first turn there");
    assert_eq!(game.snapshots().len(), 2);
    fs::write(other.join("player.gd"), function("dash", 12)).unwrap();
    let reason = game.tell(&there).unwrap();
    let expected = ["player.gd:1 dash: cyclomatic 13 (was 12)"];
    assert_eq!(findings(&reason), expected);
    game.write("player.gd", &function("dash", 13));
    let expected = ["player.gd:1 dash: cyclomatic 14 (was 6)"];
    assert_eq!(game.findings(), expected);
}

#[test]
fn a_start_deletes_snapshots_that_are_older_than_a_week() {
    let game = game("sessions-old");
    start(&game, "old");
    date_back(&game.snapshot(), 8);
    start(&game, "new");
    let new = game.snapshot();
    date_back(&new, 6);
    start(&game, "newest");
    assert_eq!(game.snapshots().len(), 2);
    assert!(new.exists());
}
