//! `hook run` and code that the parser does not understand.

mod common;

use common::{function, hook::Game};

const BROKEN: &str = "func broken(a)\n\tif a:\n\t\tpass\n";
const HELP: &str = "Look for a mistake in the line of each WARNING and the one above it. \
                    Valid code can cause it too; then leave it.";
const ONCE: &str = "This is reported only once.";

fn warning(line: usize) -> String {
    format!("player.gd:{line} WARNING: syntax not understood, scores of this file may be wrong")
}

fn game(name: &str, code: &str) -> Game {
    let game = Game::new(name, &[("player.gd", code)]);
    game.start();
    game
}

#[test]
fn a_new_syntax_error_is_reported_once() {
    let game = game("syntax-hook-new", &function("good", 1));
    game.write("player.gd", &(function("good", 1) + BROKEN));
    let reason = game.stop().unwrap();
    let first = "gdtoolkit: 1 file could not be fully measured.";
    assert_eq!(reason.lines().next(), Some(first), "{reason}");
    assert!(reason.contains(&format!("\n{}\n", warning(4))), "{reason}");
    assert!(reason.contains(HELP), "{reason}");
    assert!(reason.contains(ONCE), "{reason}");
    assert!(!reason.contains("simplify"), "{reason}");
    assert!(!reason.contains("over a limit"), "{reason}");
    assert_eq!(game.stop_active(), None);
    assert_eq!(game.stop(), None);
}

#[test]
fn a_syntax_error_in_a_new_file_is_reported() {
    let game = game("syntax-hook-file", "");
    game.write("b.gd", BROKEN);
    let expected = [warning(1).replace("player", "b")];
    assert_eq!(game.findings(), expected);
}

#[test]
fn warnings_come_before_the_findings() {
    let game = game("syntax-hook-both", "");
    game.write("player.gd", &(function("dash", 11) + BROKEN));
    let reason = game.stop().unwrap();
    let lines: Vec<_> = reason.lines().collect();
    let first = "gdtoolkit: 1 function or file is over a limit and new or worse";
    assert!(lines[0].starts_with(first), "{reason}");
    assert!(lines[1].starts_with("Limits: "), "{reason}");
    let expected = [&*warning(24), "player.gd:1 dash: cyclomatic 12"];
    assert_eq!(lines[2..4], expected, "{reason}");
    let end = lines[4..].join("\n");
    assert!(end.starts_with("If you wrote this, simplify"), "{reason}");
    assert!(end.contains(HELP), "{reason}");
    assert!(end.contains(ONCE), "{reason}");
}

#[test]
fn an_old_syntax_error_is_not_reported() {
    let game = game("syntax-hook-old", BROKEN);
    assert_eq!(game.stop(), None);
    game.write("player.gd", &(function("good", 1) + BROKEN));
    assert_eq!(game.stop(), None, "changed, but it was there before");
    game.rename("player.gd", "moved.gd");
    assert_eq!(game.stop(), None, "moved");
}

#[test]
fn an_error_that_comes_back_is_new() {
    let game = game("syntax-hook-again", BROKEN);
    game.write("player.gd", &function("good", 1));
    assert_eq!(game.stop(), None);
    game.write("player.gd", &(function("good", 1) + BROKEN));
    assert_eq!(game.findings(), [warning(4)]);
}

#[test]
fn an_agent_that_was_sent_back_hears_of_it_in_the_next_turn() {
    let game = game("syntax-hook-active", "");
    game.write("player.gd", &function("dash", 11));
    assert!(game.stop().is_some());
    game.write("player.gd", BROKEN);
    assert_eq!(game.stop_active(), None);
    assert_eq!(game.findings(), [warning(1)]);
}

/// The parser does not know all valid code, so a warning can stay for good.
#[test]
fn an_improvement_counts_in_a_file_with_an_old_syntax_error() {
    let game = game("syntax-hook-better", &(function("dash", 13) + BROKEN));
    game.write("player.gd", &(function("dash", 5) + BROKEN));
    assert_eq!(game.stop(), None);
    game.write("player.gd", &(function("dash", 11) + BROKEN));
    let finding = "player.gd:1 dash: cyclomatic 12 (was 6)".to_owned();
    assert!(game.findings().contains(&finding));
}

/// Without its `)`, the first function swallows the second one.
#[test]
fn a_repaired_file_does_not_make_old_code_look_new() {
    let old = function("old", 11);
    let game = game("syntax-hook-repaired", &(function("a", 1) + &old));
    game.write(
        "player.gd",
        &(function("a", 1).replace("(a):", "(a:") + &old),
    );
    assert!(game.findings().contains(&warning(1)));
    game.write("player.gd", &(function("a", 2) + &old));
    assert_eq!(game.stop_active(), None);
    assert_eq!(game.stop(), None);
    game.write("player.gd", &(function("a", 2) + &function("old", 12)));
    assert_eq!(game.findings(), ["player.gd:6 old: cyclomatic 13 (was 12)"]);
}

/// `old` with a mistake inside, so that the parser loses most of it
fn torn(more: &str) -> String {
    let code = function("old", 11);
    let (start, end) = code.split_at(code.find("\tif").unwrap());
    format!("{start}\tvar x = (1 +\n{end}{more}")
}

#[test]
fn a_repair_may_take_several_turns() {
    let game = game("syntax-hook-slow", &function("old", 11));
    game.write("player.gd", &torn(""));
    assert!(game.stop().is_some());
    game.write("player.gd", &torn("\nvar a = 1\n"));
    game.stop();
    game.write("player.gd", &(function("old", 11) + "\nvar b = 1\n"));
    assert_eq!(game.stop(), None);
}

#[test]
fn a_mistake_can_come_back_before_the_repair() {
    let game = game("syntax-hook-twice", &function("old", 11));
    for end in ["\nvar a = 1\n", "\nvar b = 1\n"] {
        game.write("player.gd", &torn(""));
        game.stop();
        game.write("player.gd", &(function("old", 11) + end));
        assert_eq!(game.stop(), None, "{end}");
    }
}
