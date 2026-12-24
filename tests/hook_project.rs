//! Which folder `hook run` checks.

mod common;

use std::fs;

use common::{
    function,
    hook::{CLAUDE, CODEX, Game},
    settings::others,
};

#[test]
fn the_folder_of_the_process_does_not_matter() {
    let game = Game::new("project-process", &[("scripts/a.gd", "")]);
    let elsewhere = game.root.join("elsewhere");
    fs::write(
        elsewhere.join("gdtoolkit.toml"),
        "[limits]\ncyclomatic = 99\n",
    )
    .unwrap();
    for (number, folder) in [elsewhere, game.folder.clone(), game.folder.join("scripts")]
        .iter()
        .enumerate()
    {
        game.start();
        let file = format!("{number}.gd");
        game.write(&file, &function("dash", 11));
        let input = game.input(game.agent.stop).to_string();
        let answer = game.send_from(folder, &["hook", "run"], input.as_bytes());
        let finding = format!("\\n{file}:1 dash: cyclomatic 12\\n");
        assert!(answer.stdout.contains(&finding), "{}", answer.stdout);
    }
}

#[test]
fn a_turn_below_the_project_folder_checks_all_of_it() {
    let game = Game::new("project-below", &[("scripts/deep/a.gd", "")]);
    let deep = game.folder.join("scripts/deep");
    let expected = ["player.gd:1 dash: cyclomatic 12"];
    assert_eq!(game.turn_in(&deep, "player.gd"), expected);
    // The agent went to another folder of the project.
    game.write("scripts/b.gd", &function("dash", 12));
    assert_eq!(game.findings(), ["scripts/b.gd:1 dash: cyclomatic 13"]);
}

#[test]
fn the_folder_with_the_hook_comes_before_a_repository() {
    for (name, settings, args) in [
        (
            "project-claude",
            CLAUDE,
            &["hook", "install", "--claude"][..],
        ),
        ("project-codex", CODEX, &["hook", "install", "--codex"]),
    ] {
        let game = Game::new(name, &[("module/.git/config", "")]);
        assert_eq!(game.call(args).0, 0);
        assert!(game.folder.join(settings).exists());
        let module = game.folder.join("module");
        let expected = ["player.gd:1 dash: cyclomatic 12"];
        assert_eq!(game.turn_in(&module, "player.gd"), expected, "{name}");
    }
}

#[test]
fn the_nearest_folder_with_the_hook_is_used() {
    let game = Game::new("project-nearest", &[("module/a.gd", "")]);
    game.install();
    let module = game.folder.join("module");
    for file in [CLAUDE, CODEX] {
        game.write(&format!("module/{file}"), &game.read(file));
    }
    assert_eq!(game.turn_in(&module, "player.gd"), [""; 0], "outside");
    let expected = ["b.gd:1 dash: cyclomatic 12"];
    assert_eq!(game.turn_in(&module, "module/b.gd"), expected);
}

#[test]
fn settings_without_the_hook_do_not_count() {
    let settings = format!("module/{CLAUDE}");
    let game = Game::new("project-others", &[(&settings, &others())]);
    let module = game.folder.join("module");
    let expected = ["player.gd:1 dash: cyclomatic 12"];
    assert_eq!(game.turn_in(&module, "player.gd"), expected);
}

/// Agents often work in worktrees inside the main checkout, where the hook is installed.
#[test]
fn a_worktree_is_a_project_of_its_own() {
    let git = "gitdir: /game/.git/worktrees/topic\n";
    let game = Game::new("project-linked", &[(".agents/topic/.git", git)]);
    game.install();
    let topic = game.folder.join(".agents/topic");
    let expected = ["a.gd:1 dash: cyclomatic 12"];
    assert_eq!(game.turn_in(&topic, ".agents/topic/a.gd"), expected);
    assert_eq!(game.turn_in(&topic, "player.gd"), [""; 0], "outside");
}

/// Linked worktrees and submodules have such a file.
#[test]
fn git_can_be_a_file() {
    let game = Game::new("project-worktree", &[("worktree/.git", "gitdir: ../x\n")]);
    let worktree = game.folder.join("worktree");
    let expected = ["a.gd:1 dash: cyclomatic 12"];
    assert_eq!(game.turn_in(&worktree, "worktree/a.gd"), expected);
}
