//! The game put together from the finished functions.

use doubles::drawing::{board_from, draw};
use doubles::model::{Cell, Direction};
use doubles::sprites::{self, Kind};
use doubles::{SOLUTION, state};

fn always(value: f64) -> impl FnMut() -> f64 {
    move || value
}

#[test]
fn a_new_game_has_two_tiles() {
    let board = state::create_board(&SOLUTION, &mut always(0.0));
    assert_eq!(draw(&board), "2 2 . .\n. . . .\n. . . .\n. . . .");
}

#[test]
fn a_move_slides_scores_and_adds_a_tile() {
    let start = state::start_game(board_from("2 2 . .\n. . . .\n. . . .\n. . . 4"), 10, 0);
    let after = state::move_tiles(&SOLUTION, &start, Direction::Left, &mut always(0.0));
    assert_eq!(draw(&after.present.board), "4 2 . .\n. . . .\n. . . .\n4 . . .");
    assert_eq!(after.present.score, 4);
    assert_eq!(after.present.added, Some(Cell { row: 0, col: 1 }));
    assert_eq!(after.present.direction, Some(Direction::Left));
    assert_eq!(after.best, 10);
    assert_eq!(after.previous.as_ref(), Some(&start.present));
}

#[test]
fn a_move_that_changes_nothing_is_blocked_and_adds_no_tile() {
    let start = state::start_game(board_from("2 . . .\n. . . .\n. . . .\n. . . ."), 0, 0);
    let after = state::move_tiles(&SOLUTION, &start, Direction::Left, &mut always(0.0));
    assert_eq!(after.present, start.present);
    assert_eq!(after.blocked, Some(Direction::Left));
    let moved = state::move_tiles(&SOLUTION, &after, Direction::Right, &mut always(0.0));
    assert_eq!(moved.blocked, None);
}

#[test]
fn undo_takes_back_one_move_only() {
    let start = state::start_game(board_from("2 2 . .\n. . . .\n. . . .\n. . . ."), 0, 0);
    let after = state::move_tiles(&SOLUTION, &start, Direction::Left, &mut always(0.0));
    let undone = state::undo(&SOLUTION, &after);
    assert_eq!(undone.present, start.present);
    assert!(undone.undone);
    assert_eq!(state::undo(&SOLUTION, &undone), undone);
}

#[test]
fn making_the_target_waits_until_the_player_keeps_going() {
    let start = state::start_game(board_from("512 512 . .\n. . . .\n. . . .\n. . . ."), 0, 0);
    let made = state::move_tiles(&SOLUTION, &start, Direction::Left, &mut always(0.0));
    assert_eq!(made.present.score, 1024);
    assert_eq!(made.best, 1024);
    assert!(state::is_waiting(&SOLUTION, &made));
    assert_eq!(state::move_tiles(&SOLUTION, &made, Direction::Right, &mut always(0.0)), made, "no moves while it waits");
    let going = state::keep_going(&made);
    assert!(!state::is_waiting(&SOLUTION, &going));
    assert!(state::move_tiles(&SOLUTION, &going, Direction::Right, &mut always(0.0)).previous.is_some());
}

#[test]
fn a_stuck_board_is_over_and_a_new_game_keeps_the_best() {
    let start = state::start_game(board_from("2 4 2 4\n4 2 4 2\n8 16 8 16\n32 64 32 ."), 50, 3);
    let over = state::move_tiles(&SOLUTION, &start, Direction::Right, &mut always(0.0));
    assert!(state::is_over(&SOLUTION, &over));
    assert!(!state::is_waiting(&SOLUTION, &over));
    let next = state::new_game(&SOLUTION, &over, &mut always(0.0));
    assert_eq!(next.round, 4);
    assert_eq!(next.best, 50);
    assert_eq!(next.present.score, 0);
}

#[test]
fn the_sprites_follow_the_tiles_as_they_slide_and_merge() {
    let before = board_from("2 2 . .\n. 4 . 4\n. . . .\n. . . 8");
    let layout = sprites::fresh_layout(&before, 0);
    let after = board_from("4 . . .\n8 . . .\n. . . .\n8 . . 2");
    let moved = sprites::move_layout(&layout, &after, Direction::Left, Some(Cell { row: 3, col: 3 }));
    let kinds = |kind| moved.sprites.iter().filter(|sprite| sprite.kind == kind).count();
    assert_eq!((kinds(Kind::Gone), kinds(Kind::Merged), kinds(Kind::Slid), kinds(Kind::Added)), (4, 2, 1, 1));
    let eight = moved.sprites.iter().find(|sprite| sprite.value == 8 && sprite.kind == Kind::Slid).unwrap();
    assert_eq!((eight.row, eight.col), (3, 0));

    // Boards that don't fit a move, as from unfinished steps, just show the tiles.
    let odd = sprites::move_layout(&layout, &board_from("2 . . .\n. . . .\n. . . .\n. . . ."), Direction::Left, None);
    assert_eq!(odd.sprites.len(), 1);
    assert_eq!(odd.sprites[0].kind, Kind::Still);
    let ragged = sprites::move_layout(&layout, &vec![vec![2, 2, 2], vec![]], Direction::Up, None);
    assert_eq!(ragged.sprites.len(), 3);
}
