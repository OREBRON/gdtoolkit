//! `hook run` uses the same settings as `gdtoolkit` in the project folder.

mod common;

use common::{function, hook::Game};

/// Adds the same bad function to each of these files and returns the findings.
fn turn(game: &Game, files: &[&str]) -> Vec<String> {
    game.start();
    for file in files {
        game.write(file, &function("dash", 11));
    }
    game.findings()
}

#[test]
fn limits_come_from_the_config() {
    let limits = "[limits]\ncyclomatic = 12\nparameters = 0\n";
    let game = Game::new("config-hook-limits", &[("gdtoolkit.toml", limits)]);
    game.start();
    game.write("player.gd", &function("dash", 11));
    let reason = game.stop().unwrap();
    let expected = "Limits: cognitive 15, cyclomatic 12, function-lines 50, parameters 0, \
                    nesting 4, file-lines 500";
    assert_eq!(reason.lines().nth(1), Some(expected));
    let expected = "player.gd:1 dash: parameters 1";
    assert_eq!(reason.lines().nth(2), Some(expected));
}

#[test]
fn excluded_files_are_not_checked() {
    let files = [
        ("gdtoolkit.toml", "exclude = [\"/gen\", \"*_old.gd\"]\n"),
        (".gitignore", "build/\n"),
    ];
    let game = Game::new("config-hook-exclude", &files);
    let names = [
        "gen/a.gd",
        "a_old.gd",
        "build/a.gd",
        ".hidden/a.gd",
        "addons/a.gd",
        "x/gen/a.gd",
    ];
    assert_eq!(turn(&game, &names), ["x/gen/a.gd:1 dash: cyclomatic 12"]);
}

#[test]
fn addons_can_be_included() {
    let config = ("gdtoolkit.toml", "include-addons = true\n");
    let game = Game::new("config-hook-addons", &[config]);
    let expected = ["addons/a.gd:1 dash: cyclomatic 12"];
    assert_eq!(turn(&game, &["addons/a.gd"]), expected);
}

#[test]
fn feature_flags_apply() {
    let mut game = Game::new("config-hook-flags", &[]);
    game.env = vec![
        ("GDTOOLKIT_CYCLOMATIC_THRESHOLD", "3"),
        ("GDTOOLKIT_SHADER_ANALYSIS", "false"),
    ];
    game.start();
    let shader = "if (a) { x = 1; } ".repeat(5);
    game.write("a.gdshader", &format!("void f() {{ {shader} }}\n"));
    game.write("a.gd", &function("dash", 3));
    assert_eq!(game.findings(), ["a.gd:1 dash: cyclomatic 4"]);
}

#[test]
fn an_unchanged_file_is_not_judged_by_a_new_limit() {
    let game = Game::new("config-hook-lower", &[("a.gd", &function("dash", 5))]);
    game.start();
    game.write("gdtoolkit.toml", "[limits]\ncyclomatic = 1\n");
    assert_eq!(game.stop(), None);
}

#[test]
fn a_broken_config_is_an_error_until_it_is_fixed() {
    let game = Game::new("config-hook-broken", &[("a.gd", &function("dash", 5))]);
    game.start();
    game.write("a.gd", &function("dash", 11));
    for text in [
        "limits = 3\n",
        "[limits]\ncognitiv = 3\n",
        "exclude = [\"a[z-a]\"]\n",
    ] {
        game.write("gdtoolkit.toml", text);
        for sample in [game.agent.start, game.agent.stop, game.agent.stop_active] {
            let answer = game.send(game.input(sample).to_string().as_bytes());
            assert_eq!(answer.code, 1, "{text}");
        }
    }
    game.write("gdtoolkit.toml", "");
    let expected = ["a.gd:1 dash: cyclomatic 12 (was 6)"];
    assert_eq!(game.findings(), expected);
}
