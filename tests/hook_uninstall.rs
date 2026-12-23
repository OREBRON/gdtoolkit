//! `hook uninstall` removes what `hook install` added, and nothing else.

mod common;

use common::{
    hook::{CLAUDE, CODEX, Game, date_back, modified},
    settings::{group, handler, others, ours, styles},
};
use serde_json::{Value, json};

fn uninstall(game: &Game) {
    let (code, output) = game.call(&["hook", "uninstall"]);
    let expected = format!("Claude Code: removed from {CLAUDE}\nCodex: removed from {CODEX}\n");
    assert_eq!((code, output), (0, expected));
}

#[test]
fn new_files_and_folders_are_removed() {
    let game = Game::new("uninstall-new", &[("player.gd", "")]);
    let before = game.files();
    game.install();
    assert_ne!(game.files(), before);
    uninstall(&game);
    assert_eq!(game.files(), before);
}

#[test]
fn a_folder_with_other_files_stays() {
    let files = [(".claude/rules.md", "a"), (".codex/config.toml", "")];
    let game = Game::new("uninstall-folder", &files);
    let before = game.files();
    game.install();
    uninstall(&game);
    assert_eq!(game.files(), before);
}

#[test]
fn existing_files_get_their_old_bytes_back() {
    for (number, (_, old)) in styles().iter().enumerate() {
        let files = [(CLAUDE, old.as_str()), (CODEX, old)];
        let game = Game::new(&format!("uninstall-bytes-{number}"), &files);
        let before = game.files();
        game.install();
        assert_ne!(game.files(), before);
        uninstall(&game);
        assert_eq!(game.files(), before, "{old:?}");
    }
}

/// What is left of `hooks` in the settings of Claude Code
fn left(name: &str, hooks: &Value) -> Value {
    let old = json!({"hooks": hooks}).to_string();
    let game = Game::new(name, &[(CLAUDE, &old)]);
    let (code, output) = game.call(&["hook", "uninstall"]);
    let expected = format!("Claude Code: removed from {CLAUDE}\nCodex: not in {CODEX}\n");
    assert_eq!((code, output), (0, expected));
    game.json(CLAUDE)
}

#[test]
fn other_handlers_stay() {
    let (echo, similar) = (handler("echo done"), handler("gdtoolkit hook run -v"));
    let hooks = json!({
        "SessionStart": [group()],
        "Stop": [{"matcher": "", "hooks": [echo, ours(), similar]}, group()],
    });
    let expected = json!({"Stop": [{"matcher": "", "hooks": [echo, similar]}]});
    let left = left("uninstall-others", &hooks);
    assert_eq!(left, json!({"hooks": expected}));
}

#[test]
fn every_handler_of_ours_is_removed() {
    let hooks = json!({
        "SessionStart": [group(), group()],
        "Stop": [{"hooks": [ours(), ours()]}],
        "SubagentStop": [group()],
        "PreToolUse": [{"hooks": [handler("echo")]}],
    });
    let expected = json!({"PreToolUse": [{"hooks": [handler("echo")]}]});
    let left = left("uninstall-all", &hooks);
    assert_eq!(left, json!({"hooks": expected}));
}

#[test]
fn what_was_empty_before_stays() {
    let hooks = json!({"PreToolUse": [], "Stop": [{"hooks": []}, group()]});
    let expected = json!({"PreToolUse": [], "Stop": [{"hooks": []}]});
    let left = left("uninstall-empty", &hooks);
    assert_eq!(left, json!({"hooks": expected}));
}

#[test]
fn one_agent_can_be_chosen() {
    let game = Game::new("uninstall-one", &[]);
    game.install();
    let result = game.call(&["hook", "uninstall", "--claude"]);
    let expected = format!("Claude Code: removed from {CLAUDE}\n");
    assert_eq!(result, (0, expected));
    assert!(!game.folder.join(".claude").exists());
    assert!(game.folder.join(CODEX).exists());
}

#[test]
fn without_our_hook_nothing_is_written() {
    // Written again, this file would look different.
    let old = others().replace('\n', " ");
    let game = Game::new("uninstall-nothing", &[(CLAUDE, &old)]);
    let file = game.folder.join(CLAUDE);
    let (time, before) = (date_back(&file, 1), game.files());
    let expected = format!("Claude Code: not in {CLAUDE}\nCodex: not in {CODEX}\n");
    assert_eq!(game.call(&["hook", "uninstall"]), (0, expected));
    assert_eq!(game.files(), before);
    assert_eq!(modified(&file), time);
}
