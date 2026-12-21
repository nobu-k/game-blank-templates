//! The game put together from the finished functions.

use pegsolitaire::drawing::{SOLVED, board_from, draw};
use pegsolitaire::model::{CENTER, Cell, GameState};
use pegsolitaire::{SOLUTION, game, state};

const START: &str = "
      o o o
      o o o
  o o o o o o o
  o o o . o o o
  o o o o o o o
      o o o
      o o o
";

fn cell((col, row): (i32, i32)) -> Cell {
    Cell { col, row }
}

/// A jump, from and to as (column, row).
type Jump = ((i32, i32), (i32, i32));

fn play(mut state: GameState, jumps: &[Jump]) -> GameState {
    for (from, to) in jumps {
        state = state::try_jump(&SOLUTION, &state, cell(*from), cell(*to)).expect("a jump the rules allow");
    }
    state
}

#[test]
fn the_board_starts_as_a_cross_with_an_empty_center() {
    let board = state::create_board(&SOLUTION);
    assert_eq!(board, board_from(START));
    assert_eq!(game::pegs_left(&board), 32);
    assert!(!game::peg_at(&board, CENTER));
}

#[test]
fn drawing_reads_back_what_it_draws() {
    let board = board_from(START);
    assert_eq!(board_from(&draw(&board, &[])), board);
    assert_eq!(draw(&board, &[CENTER]).lines().nth(3), Some("o o o x o o o"));
}

#[test]
fn a_whole_game_ends_with_one_peg_in_the_center_and_a_record() {
    let state = play(state::start_game(&SOLUTION, None), &SOLVED);
    let board = state::current_board(&state);
    assert_eq!(game::pegs_left(board), 1);
    assert!(game::peg_at(board, CENTER));
    assert_eq!(state.history.len(), 32);
    assert!(!game::any_jump_left(board));
    assert!(state.is_record);
    assert_eq!(state.best, Some(1));
    assert_eq!(state.picked, None);
}

#[test]
fn a_worse_game_keeps_the_best() {
    let state = play(state::start_game(&SOLUTION, Some(1)), &SOLVED);
    assert!(!state.is_record);
    assert_eq!(state.best, Some(1));
}

#[test]
fn picking_jumping_and_letting_go() {
    let start = state::start_game(&SOLUTION, None);
    let picked = state::pick(&SOLUTION, &start, cell((3, 1)));
    assert_eq!(picked.picked, Some(cell((3, 1))));
    assert_eq!(state::pick(&SOLUTION, &picked, cell((3, 1))), picked);
    // Another peg is picked instead; an empty hole it can't reach lets go.
    assert_eq!(state::pick(&SOLUTION, &picked, cell((5, 3))).picked, Some(cell((5, 3))));
    let jumped = state::pick(&SOLUTION, &picked, cell((3, 3)));
    assert_eq!(jumped.history.len(), 2);
    assert!(!game::peg_at(state::current_board(&jumped), cell((3, 2))));
    assert_eq!(state::pick(&SOLUTION, &jumped, cell((3, 1))).picked, None);
    assert_eq!(state::let_go(&picked).picked, None);
}

#[test]
fn a_peg_that_can_jump_again_stays_picked() {
    let board = board_from(
        "
      . . .
      . . .
  . . . . . . .
  o o . o . . .
  . . . . . . .
      . . .
      . . .
",
    );
    let start = GameState { history: vec![board], picked: None, best: None, is_record: false };
    let first = state::try_jump(&SOLUTION, &start, cell((0, 3)), cell((2, 3))).unwrap();
    assert_eq!(first.picked, Some(cell((2, 3))));
    let second = state::try_jump(&SOLUTION, &first, cell((2, 3)), cell((4, 3))).unwrap();
    assert_eq!(second.picked, None);
    assert_eq!(second.best, Some(1));
    assert!(second.is_record);
}

#[test]
fn jumps_the_rules_dont_allow_change_nothing() {
    let start = state::start_game(&SOLUTION, None);
    assert_eq!(state::try_jump(&SOLUTION, &start, cell((3, 0)), cell((3, 3))), None);
    assert_eq!(state::try_jump(&SOLUTION, &start, cell((3, 5)), cell((3, 8))), None);
}

#[test]
fn undo_and_restart() {
    let state = play(state::start_game(&SOLUTION, Some(5)), &SOLVED[..3]);
    let back = state::undo(&SOLUTION, &state);
    assert_eq!(back.history, state.history[..3]);
    let fresh = state::start_game(&SOLUTION, Some(5));
    assert_eq!(state::undo(&SOLUTION, &fresh), fresh);
    let restarted = state::restart(&state);
    assert_eq!(restarted.history, state.history[..1]);
    assert_eq!(restarted.best, Some(5));
}
