//! Which files `hook run` takes for unchanged, moved or new.

mod common;

use common::{
    function,
    hook::{Game, date_back},
};

/// `old.gd` has a violation that nobody has to care about.
fn game(name: &str) -> Game {
    let game = Game::new(name, &[("old.gd", &function("dash", 11))]);
    game.start();
    game
}

#[test]
fn a_file_with_the_same_content_is_unchanged() {
    let game = game("files-touched");
    game.write("old.gd", &function("dash", 11));
    date_back(&game.folder.join("old.gd"), 100);
    assert_eq!(game.stop(), None);
}

#[test]
fn a_moved_file_is_unchanged() {
    let game = game("files-moved");
    game.write("scripts/other.gd", "");
    game.rename("old.gd", "scripts/new.gd");
    assert_eq!(game.stop(), None);
    // Its scores are still known.
    game.write("scripts/new.gd", &function("dash", 12));
    let expected = ["scripts/new.gd:1 dash: cyclomatic 13 (was 12)"];
    assert_eq!(game.findings(), expected);
}

#[test]
fn a_moved_and_edited_file_is_new() {
    let game = game("files-edited");
    game.rename("old.gd", "new.gd");
    game.write("new.gd", &(function("dash", 11) + "\nvar a = 1\n"));
    assert_eq!(game.findings(), ["new.gd:1 dash: cyclomatic 12"]);
}

#[test]
fn a_copy_is_new() {
    let game = game("files-copy");
    game.write("new.gd", &function("dash", 11));
    assert_eq!(game.findings(), ["new.gd:1 dash: cyclomatic 12"]);
}

#[test]
fn a_moved_file_is_a_copy_if_its_old_path_is_used_again() {
    let game = game("files-replaced");
    game.rename("old.gd", "new.gd");
    game.write("old.gd", &function("small", 1));
    assert_eq!(game.findings(), ["new.gd:1 dash: cyclomatic 12"]);
}

#[test]
fn a_deleted_file_is_forgotten() {
    let game = game("files-deleted");
    std::fs::remove_file(game.folder.join("old.gd")).unwrap();
    assert_eq!(game.stop(), None);
    game.write("old.gd", &function("dash", 12));
    assert_eq!(game.findings(), ["old.gd:1 dash: cyclomatic 13"]);
}

/// For example, the agent looks at another branch or uses `git stash` for a turn.
#[test]
fn code_that_comes_back_is_not_new() {
    let game = game("files-back");
    let here = game.folder.join("old.gd");
    std::fs::remove_file(&here).unwrap();
    assert_eq!(game.stop(), None, "gone");
    game.write("old.gd", &function("dash", 11));
    assert_eq!(game.stop(), None, "back");
    game.write("old.gd", &function("dash", 2));
    assert_eq!(game.stop(), None, "better");
    game.write("old.gd", &function("dash", 11));
    assert_eq!(game.stop(), None, "back again");
    game.write("old.gd", &function("dash", 13));
    let expected = ["old.gd:1 dash: cyclomatic 14 (was 12)"];
    assert_eq!(game.findings(), expected, "its scores are still known");
}

#[test]
fn a_file_can_be_moved_over_another_one() {
    let game = Game::new(
        "files-over",
        &[("a.gd", ""), ("b.gd", &function("dash", 11))],
    );
    game.start();
    game.rename("b.gd", "a.gd");
    assert_eq!(game.stop(), None);
}

#[test]
fn only_the_worse_files_are_listed() {
    let game = game("files-several");
    game.write("a.gd", &function("fine", 9));
    game.write("b.gd", &function("bad", 13));
    game.write("c.gd", &function("bad", 12));
    let expected = ["b.gd:1 bad: cyclomatic 14", "c.gd:1 bad: cyclomatic 13"];
    assert_eq!(game.findings(), expected);
}
