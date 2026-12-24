//! Folders that `hook run` never takes for a project.

mod common;

use std::{env, fs, path::PathBuf};

use common::{function, hook::Game};
use serde_json::json;

/// A home folder that has the hook and a repository itself, with a project in it
fn at_home(name: &str) -> Game {
    let mut game = Game::new(name, &[("project/.git/config", "")]);
    game.install();
    game.home = game.folder.clone();
    game
}

#[test]
fn the_home_folder_does_not_count() {
    let game = at_home("project-home");
    assert_eq!(game.turn_in(&game.folder, "a.gd"), [""; 0]);
    let project = game.folder.join("project");
    let expected = ["b.gd:1 dash: cyclomatic 12"];
    assert_eq!(game.turn_in(&project, "project/b.gd"), expected);
}

#[cfg(unix)]
#[test]
fn the_home_folder_does_not_count_if_home_is_a_link() {
    let mut game = at_home("project-home-link");
    // As on macOS, where the snapshots are always below the home folder
    game.has_xdg_cache = false;
    game.home = game.root.join("link");
    std::os::unix::fs::symlink("game", &game.home).unwrap();
    assert_eq!(game.turn_in(&game.folder, "a.gd"), [""; 0]);
}

/// A folder outside of every project, deleted at the end of the test
struct Outside(PathBuf);

impl Outside {
    fn new() -> Self {
        let folder = env::temp_dir().join(format!("gdtoolkit-hook-{}", std::process::id()));
        fs::create_dir_all(&folder).unwrap();
        fs::write(folder.join("a.gd"), function("dash", 11)).unwrap();
        Self(folder)
    }
}

impl Drop for Outside {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

#[test]
fn without_a_project_folder_nothing_happens() {
    let game = Game::new("project-none", &[]);
    let outside = Outside::new();
    let outside = &*outside.0;
    let mut folders = vec![outside.ancestors().last().unwrap()];
    // Some people keep their home folder in git, and the temporary files can be in there.
    if !outside.ancestors().any(|above| above.join(".git").exists()) {
        folders.push(outside);
    }
    for folder in folders {
        for sample in [game.agent.start, game.agent.stop, game.agent.stop] {
            let mut input = game.input(sample);
            input["cwd"] = json!(folder);
            assert_eq!(game.tell(&input), None, "{input}");
        }
    }
    assert!(game.snapshots().is_empty());
}
