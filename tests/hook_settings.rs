//! What `hook install` and `hook uninstall` do with broken and linked settings files.

mod common;

use common::{
    hook::{CLAUDE, CODEX, Game},
    settings::others,
};

const BROKEN: [&str; 8] = [
    "",
    "{",
    "// a comment\n{}\n",
    "{\"hooks\": {},}",
    "[]",
    "{\"hooks\": []}",
    "{\"hooks\": {\"Stop\": {}}}",
    "{\"hooks\": {\"SessionStart\": \"gdtoolkit hook run\"}}",
];

/// Runs `command` where one file is broken and expects that it changes nothing.
fn refuses(game: &Game, command: &str, broken: &str) {
    let before = game.files();
    let (code, output) = game.call(&["hook", command]);
    assert_eq!(code, 2, "{}: {output}", game.read(broken));
    assert!(output.contains(broken), "{output}");
    assert_eq!(game.files(), before, "{output}");
}

#[test]
fn install_changes_neither_file_if_one_is_broken() {
    for (name, broken, fine) in [
        ("settings-claude", CLAUDE, CODEX),
        ("settings-codex", CODEX, CLAUDE),
    ] {
        let game = Game::new(name, &[]);
        for text in BROKEN {
            game.write(broken, text);
            refuses(&game, "install", broken);
        }
        game.write(fine, &others());
        refuses(&game, "install", broken);
    }
}

#[test]
fn uninstall_changes_neither_file_if_one_is_broken() {
    for (name, broken) in [
        ("settings-remove-claude", CLAUDE),
        ("settings-remove-codex", CODEX),
    ] {
        let game = Game::new(name, &[]);
        game.install();
        game.write(broken, "{");
        refuses(&game, "uninstall", broken);
    }
}

#[test]
fn a_broken_file_of_the_other_agent_does_not_matter() {
    let game = Game::new("settings-other", &[(CODEX, "{")]);
    for command in ["install", "uninstall"] {
        let (code, output) = game.call(&["hook", command, "--claude"]);
        assert_eq!(code, 0, "{output}");
        assert!(!output.contains("Codex"), "{output}");
    }
    assert_eq!(game.read(CODEX), "{");
}

#[cfg(unix)]
#[test]
fn a_link_stays_and_the_file_it_leads_to_is_changed() {
    let game = Game::new("settings-link", &[(CODEX, "{}")]);
    let target = game.root.join("elsewhere/settings.json");
    std::fs::write(&target, others()).unwrap();
    std::fs::create_dir(game.folder.join(".claude")).unwrap();
    let link = game.folder.join(CLAUDE);
    std::os::unix::fs::symlink("../../elsewhere/settings.json", &link).unwrap();

    game.install();
    assert!(link.is_symlink());
    let text = std::fs::read_to_string(&target).unwrap();
    assert!(text.contains("gdtoolkit hook run"), "{text}");

    let (code, output) = game.call(&["hook", "uninstall"]);
    assert_eq!(code, 0, "{output}");
    assert!(link.is_symlink());
    assert_eq!(std::fs::read_to_string(&target).unwrap(), others());
}
