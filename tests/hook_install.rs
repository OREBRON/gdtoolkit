//! `hook install` adds the hook to the settings of the agents and keeps everything else.

mod common;

use common::{
    hook::{CLAUDE, CODEX, Game, date_back, modified},
    settings::{group, handler, others, ours, styles},
};
use serde_json::{Value, json};

const NEXT: &str =
    "Start the agent in this folder. Commit the files, or git worktrees will not have the hook.";
const APPROVE: &str = " Codex runs the hook only after you approved it once: type /hooks in Codex.";

#[test]
fn new_files_are_created_for_both_agents() {
    for (name, args) in [
        ("install-new", &["hook", "install"][..]),
        ("install-both", &["hook", "install", "--codex", "--claude"]),
    ] {
        let game = Game::new(name, &[]);
        let expected =
            format!("Claude Code: added to {CLAUDE}\nCodex: added to {CODEX}\n{NEXT}{APPROVE}\n");
        assert_eq!(game.call(args), (0, expected));
        for file in [CLAUDE, CODEX] {
            let hooks = json!({"SessionStart": [group()], "Stop": [group()]});
            assert_eq!(game.json(file), json!({"hooks": hooks}));
            let start = "{\n  \"hooks\": {\n    \"SessionStart\": [\n";
            assert!(game.read(file).starts_with(start), "{}", game.read(file));
        }
    }
}

#[test]
fn one_agent_can_be_chosen() {
    let game = Game::new("install-claude", &[]);
    let expected = format!("Claude Code: added to {CLAUDE}\n{NEXT}\n");
    let result = game.call(&["hook", "install", "--claude"]);
    assert_eq!(result, (0, expected));
    assert!(!game.folder.join(".codex").exists());

    let game = Game::new("install-codex", &[]);
    let expected = format!("Codex: added to {CODEX}\n{NEXT}{APPROVE}\n");
    let result = game.call(&["hook", "install", "--codex"]);
    assert_eq!(result, (0, expected));
    assert!(!game.folder.join(".claude").exists());
}

/// Whether the lines of `old` are still there in the same order. A comma may follow them now.
fn keeps_lines(old: &str, new: &str) -> bool {
    let plain = |line: &str| line.trim_end_matches(',').to_owned();
    let mut new = new.lines().map(plain);
    old.lines()
        .all(|line| new.any(|other| other == plain(line)))
}

#[test]
fn existing_settings_stay_as_they_are() {
    for (number, (indentation, old)) in styles().iter().enumerate() {
        let game = Game::new(&format!("install-merge-{number}"), &[(CLAUDE, old)]);
        game.install();
        let new = game.read(CLAUDE);
        assert!(keeps_lines(old, &new), "{new}");
        assert_eq!(old.ends_with('\n'), new.ends_with('\n'), "{new:?}");
        for line in new.lines() {
            let rest = line.trim_start_matches(indentation);
            assert!(!rest.starts_with([' ', '\t']), "{line:?}");
        }
        let mut expected: Value = serde_json::from_str(old).unwrap();
        let hooks = &mut expected["hooks"];
        hooks["Stop"].as_array_mut().unwrap().push(group());
        hooks["SessionStart"] = json!([group()]);
        assert_eq!(game.json(CLAUDE), expected);
    }
}

#[test]
fn a_second_time_nothing_is_written() {
    let game = Game::new("install-twice", &[(CLAUDE, &others())]);
    let (code, first) = game.call(&["hook", "install"]);
    assert_eq!(code, 0, "{first}");
    // Written again, this file would look different.
    game.write(CODEX, &game.json(CODEX).to_string());
    let files = [CLAUDE, CODEX].map(|file| game.folder.join(file));
    let times = files.each_ref().map(|file| date_back(file, 1));
    let before = game.files();
    let (code, second) = game.call(&["hook", "install"]);
    assert_eq!((code, second), (0, first.replace("added to", "already in")));
    assert_eq!(game.files(), before);
    assert_eq!(files.each_ref().map(|file| modified(file)), times);
}

#[test]
fn only_the_missing_event_is_added() {
    let mut own = ours();
    own["timeout"] = json!(5);
    let stop = json!([{"matcher": "", "hooks": [handler("echo done"), own]}]);
    let old = json!({"hooks": {"Stop": stop}}).to_string();
    let game = Game::new("install-half", &[(CLAUDE, &old)]);
    let (code, output) = game.call(&["hook", "install", "--claude"]);
    assert_eq!(code, 0, "{output}");
    let added = format!("Claude Code: added to {CLAUDE}\n");
    assert!(output.starts_with(&added), "{output}");
    let hooks = json!({"Stop": stop, "SessionStart": [group()]});
    assert_eq!(game.json(CLAUDE), json!({"hooks": hooks}));
}

#[test]
fn a_similar_command_is_not_ours() {
    for (number, command) in [
        "gdtoolkit hook run -v",
        "/bin/gdtoolkit hook run",
        "gdtoolkit",
    ]
    .iter()
    .enumerate()
    {
        let similar = json!({"hooks": [handler(command)]});
        let old = json!({"hooks": {"Stop": [similar]}}).to_string();
        let game = Game::new(&format!("install-similar-{number}"), &[(CLAUDE, &old)]);
        game.install();
        assert_eq!(
            game.json(CLAUDE)["hooks"]["Stop"],
            json!([similar, group()])
        );
    }
}
