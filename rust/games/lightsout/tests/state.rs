use std::collections::BTreeMap;

use kit::Random;
use lightsout::drawing::{board_from, draw};
use lightsout::model::{Board, Cell, GameState, SIZES};
use lightsout::{SOLUTION as RULES, game, state};

fn plus() -> Board {
    board_from(". # .\n# # #\n. # .")
}

const MIDDLE: Cell = Cell { col: 1, row: 1 };

fn press_at(current: &GameState, cell: Cell) -> GameState {
    state::press_light(&RULES, current, cell)
}

fn no_best() -> BTreeMap<usize, u32> {
    BTreeMap::new()
}

#[test]
fn create_puzzle_makes_puzzles_with_lights_on() {
    for size in SIZES {
        let mut random = Random::seeded(size as u64);
        for _ in 0..50 {
            let board = state::create_puzzle(&RULES, size, &mut || random.next_f64());
            assert_eq!(board.len(), size);
            assert!(board.iter().all(|row| row.len() == size));
            assert!(game::count_lit(&board) > 0);
        }
    }
}

#[test]
fn create_puzzle_tries_again_when_the_random_presses_cancel_out() {
    // Twelve zeros press the top left light six times: a dark board.
    let mut rest = Random::seeded(1);
    let mut calls = 0;
    let mut random = || {
        calls += 1;
        if calls <= 12 { 0.0 } else { rest.next_f64() }
    };
    assert!(game::count_lit(&state::create_puzzle(&RULES, 3, &mut random)) > 0);
}

#[test]
fn hint_for_solves_any_puzzle_in_at_most_three_hints() {
    for size in SIZES {
        let mut random = Random::seeded(size as u64 * 7);
        for _ in 0..200 {
            let mut board = state::create_puzzle(&RULES, size, &mut || random.next_f64());
            let mut hints = 0;
            while !game::is_solved(&board) {
                assert!(hints < 3);
                let hint = state::hint_for(&RULES, &board);
                assert!(!hint.cells.is_empty());
                board = state::press_all(&RULES, board, &hint.cells);
                hints += 1;
            }
        }
    }
}

#[test]
fn hint_for_marks_lights_in_the_top_row_once_only_the_bottom_row_is_lit() {
    let board = board_from(". . . . .\n. . . . .\n. . . . .\n. . . . .\n# . . . #");
    let hint = state::hint_for(&RULES, &board);
    assert!(hint.is_top_row);
    assert_eq!(draw(&board, &hint.cells), "x x . . .\n. . . . .\n. . . . .\n. . . . .\n# . . . #");
}

#[test]
fn hint_for_marks_nothing_on_a_dark_board() {
    let dark = state::press_all(&RULES, plus(), &[MIDDLE]);
    assert!(state::hint_for(&RULES, &dark).cells.is_empty());
}

#[test]
fn counts_presses_and_records_the_fewest_when_every_light_is_off() {
    let solved = press_at(&state::start_game(3, plus(), no_best()), MIDDLE);
    assert!(game::is_solved(&solved.board));
    assert_eq!(solved.presses, 1);
    assert!(solved.is_record);
    assert_eq!(solved.best, BTreeMap::from([(3, 1)]));
}

#[test]
fn keeps_a_best_that_took_fewer_presses() {
    let mut current = state::start_game(3, plus(), BTreeMap::from([(3, 1), (5, 9)]));
    current = press_at(&current, Cell { col: 0, row: 0 });
    current = press_at(&current, Cell { col: 0, row: 0 });
    current = press_at(&current, MIDDLE);
    assert_eq!(current.presses, 3);
    assert!(game::is_solved(&current.board));
    assert!(!current.is_record);
    assert_eq!(current.best, BTreeMap::from([(3, 1), (5, 9)]));
}

#[test]
fn ignores_presses_off_the_board_and_after_the_win() {
    let start = state::start_game(3, plus(), no_best());
    assert_eq!(press_at(&start, Cell { col: 3, row: 0 }), start);
    assert_eq!(press_at(&start, Cell { col: -1, row: 0 }), start);
    let solved = press_at(&start, MIDDLE);
    assert_eq!(press_at(&solved, MIDDLE), solved);
}

#[test]
fn keeps_the_rest_of_a_hint_while_its_marked_lights_are_pressed() {
    let board = board_from("# . .\n. . .\n. . .");
    let hinted = state::show_hint(&RULES, &state::start_game(3, board, no_best()));
    assert_eq!(hinted.hint.as_ref().unwrap().cells.len(), 3);

    let marked = press_at(&hinted, Cell { col: 1, row: 2 });
    assert_eq!(marked.hint.as_ref().unwrap().cells.len(), 2);
    assert_eq!(press_at(&marked, Cell { col: 2, row: 0 }).hint, None);

    let done = press_at(&press_at(&marked, Cell { col: 0, row: 1 }), Cell { col: 0, row: 2 });
    assert_eq!(done.hint, None);
    assert_eq!(draw(&done.board, &[]), ". . .\n. . .\n# . #");
}

#[test]
fn restarts_the_same_puzzle_and_keeps_the_best() {
    let played = press_at(&state::start_game(3, plus(), BTreeMap::from([(4, 7)])), Cell { col: 2, row: 2 });
    assert_eq!(played.presses, 1);
    let restarted = state::restart(&played);
    assert_eq!(restarted.board, plus());
    assert_eq!(restarted.presses, 0);
    assert_eq!(restarted.best, BTreeMap::from([(4, 7)]));
}

#[test]
fn starts_a_new_game_of_another_size_without_losing_the_best() {
    let solved = press_at(&state::start_game(3, plus(), no_best()), MIDDLE);
    let mut random = Random::seeded(3);
    let next = state::new_game(&RULES, &solved, 5, &mut || random.next_f64());
    assert_eq!((next.size, next.board.len(), next.presses, next.hint), (5, 5, 0, None));
    assert_eq!(next.best, BTreeMap::from([(3, 1)]));
}
