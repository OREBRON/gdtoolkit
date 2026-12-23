//! `hook` is a command, but everything else keeps its meaning.

mod common;

use common::{assert_mentions, function, hook::Game};

/// Every word that could be taken for a command is also a folder.
fn game(name: &str) -> Game {
    let good = function("good", 1);
    let game = Game::new(name, &[("player.gd", &good)]);
    for folder in ["hook", "help", "install", "uninstall", "run", "instal"] {
        game.write(&format!("{folder}/a.gd"), &good);
    }
    game
}

#[test]
fn hook_alone_prints_the_usage() {
    let (code, output) = game("cli-alone").call(&["hook"]);
    assert_eq!(code, 2, "{output}");
    for text in ["usage", "install", "uninstall"] {
        assert_mentions(&output, text);
    }
}

#[test]
fn mistakes_install_nothing() {
    let game = game("cli-mistakes");
    let before = game.files();
    for args in [
        &["hook", "instal"][..],
        &["hook", "install", "player.gd"],
        &["hook", "install", "--cursor"],
        &["hook", "uninstall", "player.gd"],
    ] {
        let (code, output) = game.call(args);
        assert_eq!(code, 2, "{args:?}: {output}");
        assert_eq!(game.files(), before, "{args:?}");
    }
}

#[test]
fn options_of_the_check_cannot_be_combined_with_hook() {
    // `hook` after an option is a path, and there is none here.
    let game = Game::new("cli-options", &[("player.gd", &function("good", 1))]);
    let before = game.files();
    for option in [
        &["--limit", "3"][..],
        &["--base", "main"],
        &["--max-cognitive", "3"],
        &["--format", "json"],
        &["--all"],
    ] {
        for command in ["install", "uninstall"] {
            for args in [
                [option, &["hook", command]].concat(),
                [&["hook", command], option].concat(),
            ] {
                let (code, output) = game.call(&args);
                assert_eq!(code, 2, "{args:?}: {output}");
                assert_eq!(game.files(), before, "{args:?}");
            }
        }
    }
}

#[test]
fn files_and_folders_with_these_names_can_be_checked() {
    let game = game("cli-paths");
    let before = game.files();
    for (args, files) in [
        (&["./hook"][..], 1),
        (&["./hook", "install"], 2),
        (&["help"], 1),
        (&["install"], 1),
        (&["player.gd", "hook"], 2),
        (&["player.gd", "hook", "install"], 3),
        (&["."], 7),
    ] {
        let (code, output) = game.call(args);
        let verdict = format!("PASS: 0 over the limit in {files} files.\n");
        assert_eq!(code, 0, "{args:?}: {output}");
        assert!(output.starts_with(&verdict), "{args:?}: {output}");
    }
    assert_eq!(game.files(), before);
}

#[test]
fn the_value_of_an_option_can_be_hook() {
    let game = game("cli-value");
    for args in [&["--exclude", "hook"][..], &["--exclude", "hook", "."]] {
        let (code, output) = game.call(args);
        let verdict = "PASS: 0 over the limit in 6 files. Excluded 1 by pattern.\n";
        assert_eq!(code, 0, "{args:?}: {output}");
        assert!(output.starts_with(verdict), "{args:?}: {output}");
    }
}
