//! Every turn of an agent is compared with the one before.

mod common;

use common::{
    function,
    hook::{CLAUDE_CODE, CODEX_CLI, Game, findings},
};

/// A project where only the cognitive score of `dash` can be over a limit
fn game(name: &str, ifs: usize) -> Game {
    let limits = "[limits]\ncyclomatic = 99\nfunction-lines = 99\n";
    let code = function("dash", ifs);
    Game::new(name, &[("player.gd", &code), ("gdtoolkit.toml", limits)])
}

fn finding(score: usize, before: usize) -> [String; 1] {
    [format!(
        "player.gd:1 dash: cognitive {score} (was {before})"
    )]
}

#[test]
fn nothing_is_said_if_nothing_is_new_or_worse() {
    let old = function("good", 1) + &function("bad", 11);
    let game = Game::new("turns-silent", &[("player.gd", &old)]);
    game.start();
    assert_eq!(game.stop(), None, "nothing changed");
    for (now, change) in [
        (function("good", 2) + &function("bad", 11), "moved down"),
        (
            function("bad", 11) + &function("new", 9),
            "within the limits",
        ),
        (function("bad", 10), "better"),
        (String::new(), "removed"),
    ] {
        game.write("player.gd", &now);
        assert_eq!(game.stop(), None, "{change}");
    }
}

#[test]
fn everything_is_reported_only_once() {
    let game = game("turns-once", 12);
    game.start();
    game.write("player.gd", &function("dash", 19));
    assert_eq!(game.findings(), finding(19, 12));
    assert_eq!(game.stop_active(), None);
    assert_eq!(game.stop(), None);
    game.write("player.gd", &(function("dash", 19) + "\n# more\n"));
    assert_eq!(game.stop(), None);
}

#[test]
fn a_turn_is_compared_with_the_one_before() {
    for (name, agent) in [("turns-claude", CLAUDE_CODE), ("turns-codex", CODEX_CLI)] {
        let game = Game {
            agent,
            ..game(name, 12)
        };
        game.start();
        game.write("player.gd", &function("dash", 19));
        assert_eq!(game.findings(), finding(19, 12));
        game.write("player.gd", &function("dash", 14));
        assert_eq!(game.stop_active(), None);
        game.write("player.gd", &function("dash", 17));
        assert_eq!(game.findings(), finding(17, 14));
    }
}

#[test]
fn a_silent_turn_is_the_new_measure_too() {
    let game = game("turns-better", 19);
    game.start();
    game.write("player.gd", &function("dash", 16));
    assert_eq!(game.stop(), None);
    game.write("player.gd", &function("dash", 18));
    assert_eq!(game.findings(), finding(18, 16));
}

#[test]
fn an_agent_that_was_sent_back_is_not_sent_back_again() {
    for (name, agent) in [
        ("turns-active-claude", CLAUDE_CODE),
        ("turns-active-codex", CODEX_CLI),
    ] {
        let game = Game {
            agent,
            ..game(name, 12)
        };
        game.start();
        game.write("player.gd", &function("dash", 19));
        assert_eq!(game.findings(), finding(19, 12));
        game.write("player.gd", &function("dash", 22));
        assert_eq!(game.stop_active(), None);
        assert_eq!(game.stop_active(), None);
        assert_eq!(game.findings(), finding(22, 19), "left for the next turn");
        assert_eq!(game.stop(), None);
    }
}

#[test]
fn a_renamed_function_is_new() {
    let game = game("turns-renamed", 19);
    game.start();
    game.write("player.gd", &function("jump", 19));
    assert_eq!(game.findings(), ["player.gd:1 jump: cognitive 19"]);
}

/// `stop_hook_active` can also come from another hook or from `/goal`.
#[test]
fn another_hook_does_not_silence_this_one() {
    let game = game("turns-other-hook", 12);
    game.start();
    assert_eq!(game.stop(), None);
    game.write("player.gd", &function("dash", 19));
    let reason = game.stop_active().unwrap();
    assert_eq!(findings(&reason), finding(19, 12));
    game.write("player.gd", &function("dash", 22));
    assert_eq!(game.stop_active(), None, "only one time in a row");
    assert_eq!(game.findings(), finding(22, 19));
}

#[test]
fn an_improvement_counts_although_something_else_is_left() {
    let game = game("turns-improved", 30);
    game.start();
    let write = |dash, helper| {
        let code = function("dash", dash) + &function("helper", helper);
        game.write("player.gd", &code);
    };
    write(31, 1);
    assert_eq!(game.findings(), finding(31, 30));
    write(5, 20);
    assert_eq!(game.stop_active(), None);
    write(25, 20);
    let expected = [
        "player.gd:1 dash: cognitive 25 (was 5)",
        "player.gd:52 helper: cognitive 20 (was 1)",
    ];
    assert_eq!(game.findings(), expected);
}
