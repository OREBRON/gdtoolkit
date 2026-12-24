//! Whatever goes wrong in `hook run`, it never blocks the agent. `Game` checks on every call that
//! the exit code is not 2, that errors are only on stderr, and that the project stays as it is.

mod common;

use std::fs;

use common::{function, hook::Game};
use serde_json::{Value, json};

/// A project where the next stop has something to report
fn game(name: &str) -> Game {
    let game = Game::new(name, &[("player.gd", &function("dash", 5))]);
    game.start();
    game.write("player.gd", &function("dash", 11));
    game
}

#[test]
fn invalid_input_is_an_error() {
    let game = game("errors-input");
    let stop = game.input(game.agent.stop).to_string();
    for input in [
        &b""[..],
        b"no JSON",
        b"[]",
        b"\"Stop\"",
        b"\xff\xfe",
        &stop.as_bytes()[..stop.len() - 1],
        (stop.clone() + "}").as_bytes(),
    ] {
        let answer = game.send(input);
        let text = String::from_utf8_lossy(input);
        assert_eq!(answer.code, 1, "{text}");
    }
    assert!(game.stop().is_some());
}

/// One such file must not switch off the hook for the whole project.
#[test]
fn code_that_is_not_utf_8_is_still_checked() {
    let game = game("errors-encoding");
    let code = [b"# \xe9\n", function("run", 11).as_bytes()].concat();
    fs::write(game.folder.join("b.gd"), code).unwrap();
    let expected = [
        "b.gd:2 run: cyclomatic 12",
        "player.gd:1 dash: cyclomatic 12 (was 6)",
    ];
    assert_eq!(game.findings(), expected);
}

#[test]
fn unknown_arguments_are_an_error() {
    let game = game("errors-arguments");
    let input = game.input(game.agent.stop).to_string();
    for extra in [
        &["extra"][..],
        &["--claude"],
        &["--unknown"],
        &["--limit", "3"],
        &["--limit", "x"],
        &["--base"],
        &["player.gd", "hook"],
    ] {
        let args = [&["hook", "run"], extra].concat();
        let answer = game.send_from(&game.folder, &args, input.as_bytes());
        assert_eq!(answer.code, 1, "{args:?}: {}", answer.stdout);
    }
    assert!(game.stop().is_some());
}

#[test]
fn unknown_events_and_fields_are_ignored() {
    let game = game("errors-unknown");
    let mut input = game.input(game.agent.stop);
    for event in ["SubagentStop", "PreToolUse", "SessionEnd", "stop", ""] {
        input["hook_event_name"] = json!(event);
        assert_eq!(game.tell(&input), None, "{event}");
    }
    input["hook_event_name"] = json!("Stop");
    input["something_new"] = json!({"a": [1, null]});
    assert!(game.tell(&input).is_some());
}

/// Whether each of these is an error or ignored does not matter here.
#[test]
fn odd_values_never_block() {
    let game = game("errors-odd");
    assert!(game.stop().is_some());
    let file = json!(game.folder.join("player.gd"));
    let gone = json!(game.folder.join("gone"));
    let odd = [
        Value::Null,
        json!(5),
        json!("x"),
        json!([5]),
        json!({}),
        file,
        gone,
    ];
    let fields = [
        "hook_event_name",
        "session_id",
        "cwd",
        "stop_hook_active",
        "source",
    ];
    for field in fields.iter().chain(&["background_tasks"]) {
        for sample in [game.agent.start, game.agent.stop] {
            for value in &odd {
                let mut input = game.input(sample);
                input[field] = value.clone();
                let answer = game.send(input.to_string().as_bytes());
                assert_eq!(answer.stdout, "", "{input}");
            }
            let mut input = game.input(sample);
            input.as_object_mut().unwrap().remove(*field);
            let answer = game.send(input.to_string().as_bytes());
            assert_eq!(answer.stdout, "", "{input}");
        }
    }
}

#[test]
fn code_that_is_no_text_never_blocks() {
    let game = game("errors-text");
    assert!(game.stop().is_some());
    std::fs::write(game.folder.join("binary.gd"), b"\xff\xfe\x00\x01").unwrap();
    for sample in [game.agent.start, game.agent.stop, game.agent.stop_active] {
        let answer = game.send(game.input(sample).to_string().as_bytes());
        assert_eq!(answer.stdout, "", "{sample}");
    }
}

#[cfg(unix)]
#[test]
fn a_file_that_cannot_be_read_is_an_error() {
    use std::{fs, os::unix::fs::PermissionsExt};
    let game = game("errors-unreadable");
    game.write("secret.gd", "");
    let secret = game.folder.join("secret.gd");
    let set_mode = |mode| fs::set_permissions(&secret, fs::Permissions::from_mode(mode)).unwrap();
    set_mode(0o000);
    // An administrator can read everything.
    if fs::read(&secret).is_err() {
        let answer = game.send(game.input(game.agent.stop).to_string().as_bytes());
        assert_eq!(answer.code, 1);
    }
    set_mode(0o644);
    let expected = ["player.gd:1 dash: cyclomatic 12 (was 6)"];
    assert_eq!(game.findings(), expected, "still not reported");
}
