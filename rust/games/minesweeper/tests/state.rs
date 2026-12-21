use std::collections::BTreeMap;

use minesweeper::drawing::{board_from, draw};
use minesweeper::model::{Board, Cell, GameState, LEVELS, Phase, Square};
use minesweeper::{SOLUTION as RULES, game, state};

const CENTER: Cell = Cell { col: 4, row: 4 };

fn cell(col: usize, row: usize) -> Cell {
    Cell { col, row }
}

/// A game in progress on a board drawn as in drawing.rs.
fn playing(drawing: &str, best: &[(&'static str, u32)]) -> GameState {
    GameState {
        board: board_from(drawing),
        phase: Phase::Playing,
        started_at: Some(0.0),
        ..state::start_game(LEVELS[0], 1, best.iter().copied().collect())
    }
}

fn count(board: &Board, test: impl Fn(&Square) -> bool) -> usize {
    board.iter().flatten().filter(|square| test(square)).count()
}

#[test]
fn create_board_makes_a_square_board_of_covered_squares_without_mines() {
    let board = state::create_board(9);
    assert_eq!(board.len(), 9);
    assert!(board.iter().all(|squares| squares.len() == 9));
    assert_eq!(count(&board, |square| square.is_mine || square.is_revealed || square.is_flagged), 0);
}

#[test]
fn lay_mines_puts_mines_on_the_given_cells_only() {
    let board = state::lay_mines(state::create_board(3), &[cell(2, 0), cell(0, 1), cell(7, 7)]);
    assert_eq!(draw(&board), ". . *\n* . .\n. . .");
}

#[test]
fn the_first_reveal_places_the_mines_away_from_the_square_and_opens_an_area() {
    for seed in 0..50 {
        for level in LEVELS {
            let start = state::start_game(level, seed, BTreeMap::new());
            let size = level.size;
            let at = cell(seed as usize % size, (seed as usize * 7) % size);
            let next = state::open(&RULES, &start, at, 1.0);
            assert_eq!(next.phase, Phase::Playing);
            assert_eq!(next.started_at, Some(1.0));
            assert_eq!(count(&next.board, |square| square.is_mine), level.mines);
            for near in std::iter::once(at).chain(game::neighbors_of(at, size)) {
                assert!(!next.board[near.row][near.col].is_mine);
            }
            assert_eq!(game::count_mines_around(&next.board, at), 0);
            assert!(count(&next.board, |square| square.is_revealed) > 1);
        }
    }
}

#[test]
fn the_same_seed_places_the_same_mines() {
    let play = || state::open(&RULES, &state::start_game(LEVELS[0], 42, BTreeMap::new()), CENTER, 0.0);
    assert_eq!(draw(&play().board), draw(&play().board));
}

#[test]
fn a_flagged_square_does_not_open() {
    let flagged = state::flag(&RULES, &state::start_game(LEVELS[0], 1, BTreeMap::new()), CENTER);
    assert_eq!(state::open(&RULES, &flagged, CENTER, 0.0), flagged);
}

#[test]
fn revealing_opens_more_of_the_board() {
    let next = state::open(&RULES, &playing("* . .\n. . .\n. . .", &[]), cell(1, 0), 0.5);
    assert_eq!(draw(&next.board), "* 1 .\n. . .\n. . .");
    assert_eq!(next.phase, Phase::Playing);
}

#[test]
fn a_mine_loses_shows_the_other_mines_and_ignores_further_moves() {
    let next = state::open(&RULES, &playing("* . F\n. . f\n* . .", &[]), cell(0, 2), 3.5);
    assert_eq!(next.phase, Phase::Lost);
    assert_eq!(next.exploded, vec![cell(0, 2)]);
    assert_eq!(draw(&next.board), "X . F\n. . f\nX . .");
    assert_eq!(next.ended_at, Some(3.5));
    assert_eq!(state::open(&RULES, &next, cell(1, 1), 4.0), next);
    assert_eq!(state::flag(&RULES, &next, cell(1, 1)), next);
}

#[test]
fn revealing_every_safe_square_wins_and_keeps_the_best_time() {
    let won = state::open(&RULES, &playing("* 1 0\n1 1 0\n. 0 0", &[]), cell(0, 2), 12.9);
    assert_eq!(won.phase, Phase::Won);
    assert_eq!(draw(&won.board), "F 1 0\n1 1 0\n0 0 0");
    assert_eq!(won.best, BTreeMap::from([("beginner", 12)]));
    assert!(won.is_record);

    let slower = state::open(&RULES, &playing("* 1 0\n1 1 0\n. 0 0", &[("beginner", 10)]), cell(0, 2), 12.9);
    assert_eq!(slower.best, BTreeMap::from([("beginner", 10)]));
    assert!(!slower.is_record);
}

#[test]
fn a_click_on_a_number_chords_and_a_wrong_flag_loses() {
    let right = state::open(&RULES, &playing(". . .\n. 1 .\n. . F", &[]), cell(1, 1), 0.0);
    assert_eq!(right.phase, Phase::Won);
    let wrong = state::open(&RULES, &playing("f . .\n. 1 .\n. . *", &[]), cell(1, 1), 0.0);
    assert_eq!(wrong.phase, Phase::Lost);
    assert_eq!(wrong.exploded, vec![cell(2, 2)]);
}

#[test]
fn a_click_on_a_number_without_enough_flags_does_nothing() {
    let start = playing(". . .\n. 1 .\n. . *", &[]);
    assert_eq!(state::open(&RULES, &start, cell(1, 1), 0.0), start);
}

#[test]
fn flags_come_and_go_on_covered_squares() {
    let start = playing("* 1\n. .", &[]);
    let flagged = state::flag(&RULES, &start, cell(0, 0));
    assert_eq!(draw(&flagged.board), "F 1\n. .");
    assert_eq!(draw(&state::flag(&RULES, &flagged, cell(0, 0)).board), "* 1\n. .");
    assert_eq!(state::flag(&RULES, &start, cell(1, 0)), start);
    assert_eq!(state::flag(&RULES, &start, cell(5, 5)), start);
}

#[test]
fn a_new_game_on_any_level_keeps_the_best_times() {
    let next = state::new_game(&playing("* 1\n. .", &[("beginner", 30)]), LEVELS[1], 7);
    assert_eq!(next.board.len(), 16);
    assert_eq!(next.phase, Phase::Ready);
    assert_eq!(next.best, BTreeMap::from([("beginner", 30)]));
}

#[test]
fn a_whole_game_is_won_by_revealing_every_safe_square() {
    let mut current = state::open(&RULES, &state::start_game(LEVELS[1], 3, BTreeMap::new()), CENTER, 0.0);
    for row in 0..16 {
        for col in 0..16 {
            if !current.board[row][col].is_mine {
                current = state::open(&RULES, &current, cell(col, row), 61.0);
            }
        }
    }
    assert_eq!(current.phase, Phase::Won);
    assert_eq!(current.best, BTreeMap::from([("intermediate", 61)]));
    assert_eq!(count(&current.board, |square| square.is_flagged), 40);
}

#[test]
fn seconds_between_counts_whole_seconds_from_0_up_to_999() {
    assert_eq!(state::seconds_between(None, 5.0), 0);
    assert_eq!(state::seconds_between(Some(1.0), 2.999), 1);
    assert_eq!(state::seconds_between(Some(1.0), 0.5), 0);
    assert_eq!(state::seconds_between(Some(0.0), 5000.0), 999);
}
