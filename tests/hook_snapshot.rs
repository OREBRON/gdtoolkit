//! Snapshots that are missing, damaged, old or cannot be written.

mod common;

use std::fs;

use common::{function, hook::Game};
use serde_json::{Value, json};

fn game(name: &str) -> Game {
    Game::new(name, &[("player.gd", &function("dash", 5))])
}

/// Without a usable snapshot, a stop takes a new one. The next stop is compared with it.
fn assert_counts_as_missing(game: &Game, change: &str) {
    game.write("player.gd", &function("dash", 11));
    assert_eq!(game.stop(), None, "{change}");
    game.write("player.gd", &function("dash", 12));
    let expected = ["player.gd:1 dash: cyclomatic 13 (was 12)"];
    assert_eq!(game.findings(), expected, "{change}");
    game.write("player.gd", &function("dash", 5));
}

#[test]
fn a_deleted_snapshot() {
    let game = game("snapshot-deleted");
    game.start();
    fs::remove_file(game.snapshot()).unwrap();
    assert_counts_as_missing(&game, "deleted");
}

#[test]
fn damaged_snapshots() {
    let game = game("snapshot-damaged");
    game.start();
    let intact = fs::read(game.snapshot()).unwrap();
    let half = &intact[..intact.len() / 2];
    for damaged in [
        &b""[..],
        half,
        b"\xff\xfe\x00",
        b"null",
        b"[]",
        b"{}",
        b"no JSON",
    ] {
        game.start();
        fs::write(game.snapshot(), damaged).unwrap();
        let text = String::from_utf8_lossy(damaged);
        assert_counts_as_missing(&game, &text);
    }
}

#[test]
fn a_snapshot_with_another_format_version() {
    let game = game("snapshot-version");
    game.start();
    let file = game.snapshot();
    let mut snapshot: Value = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    // The version has to be a number that is not inside something else.
    let fields = snapshot.as_object_mut().unwrap().values_mut();
    let numbers: Vec<_> = fields.filter(|value| value.is_number()).collect();
    assert!(!numbers.is_empty());
    for number in numbers {
        *number = json!(number.as_u64().unwrap() + 1);
    }
    fs::write(&file, snapshot.to_string()).unwrap();
    assert_counts_as_missing(&game, "version");
}

/// A stop with something to report
fn stop_after_a_change(game: &Game) -> common::hook::Answer {
    game.write("player.gd", &function("dash", 11));
    let input = game.input(game.agent.stop);
    game.send(input.to_string().as_bytes())
}

#[test]
fn a_cache_that_cannot_be_created_is_an_error() {
    let game = game("snapshot-no-cache");
    let sessions = game.sessions();
    let gdtoolkit = sessions.parent().unwrap();
    fs::create_dir_all(gdtoolkit.parent().unwrap()).unwrap();
    fs::write(gdtoolkit, "not a folder").unwrap();
    let input = game.input(game.agent.start);
    assert_eq!(game.send(input.to_string().as_bytes()).code, 1);
    assert_eq!(stop_after_a_change(&game).code, 1);
}

/// Makes a folder read-only until the end of the test.
#[cfg(unix)]
struct Locked(std::path::PathBuf);

#[cfg(unix)]
impl Locked {
    fn new(folder: std::path::PathBuf) -> Self {
        let locked = Self(folder);
        locked.set_mode(0o555);
        locked
    }

    fn set_mode(&self, mode: u32) {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(&self.0, fs::Permissions::from_mode(mode)).unwrap();
    }

    /// An administrator can write everywhere.
    fn works(&self) -> bool {
        fs::write(self.0.join("probe"), "").is_err()
    }
}

#[cfg(unix)]
impl Drop for Locked {
    fn drop(&mut self) {
        self.set_mode(0o755);
    }
}

/// It would be reported again and again.
#[cfg(unix)]
#[test]
fn nothing_is_reported_if_the_new_snapshot_cannot_be_written() {
    let game = game("snapshot-read-only");
    game.start();
    let locked = Locked::new(game.sessions());
    if !locked.works() {
        return;
    }
    assert_eq!(stop_after_a_change(&game).code, 1);
    drop(locked);
    let expected = ["player.gd:1 dash: cyclomatic 12 (was 6)"];
    assert_eq!(game.findings(), expected);
}
