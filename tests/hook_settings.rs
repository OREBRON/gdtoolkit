//! What `hook install` and `hook uninstall` do with broken and linked settings files.

mod common;

use std::fs;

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

#[test]
fn a_read_only_file_is_left_alone() {
    let game = Game::new("settings-read-only", &[(CLAUDE, &others())]);
    let file = game.folder.join(CLAUDE);
    let set = |readonly| {
        let mut permissions = fs::metadata(&file).unwrap().permissions();
        permissions.set_readonly(readonly);
        fs::set_permissions(&file, permissions).unwrap();
    };
    set(true);
    let before = game.files();
    let (code, output) = game.call(&["hook", "install", "--claude"]);
    let after = game.files();
    set(false);
    assert_eq!(code, 2, "{output}");
    assert!(output.contains(CLAUDE), "{output}");
    assert_eq!(after, before);
}

/// The shell allows no program to write a single byte, as on a full disk.
#[cfg(unix)]
#[test]
fn a_failed_write_keeps_the_old_file() {
    let game = Game::new("settings-full-disk", &[(CLAUDE, &others())]);
    let before = game.files();
    let mut shell = game.command_of("sh", &game.folder);
    let script = "trap '' XFSZ; ulimit -f 0; exec \"$0\" hook install --claude";
    let program = env!("CARGO_BIN_EXE_gdtoolkit");
    let output = shell.args(["-c", script, program]).output().unwrap();
    assert_eq!(output.status.code(), Some(2));
    assert_eq!(game.files(), before);
}
