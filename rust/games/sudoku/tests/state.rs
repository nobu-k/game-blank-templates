//! The game's rules, on the finished functions, without a window.

use std::collections::BTreeMap;

use sudoku::app::{describe, load_best};
use sudoku::grids::{draw, grid_from};
use sudoku::model::{GameState, Grid, Level, Notice, Position};
use sudoku::puzzles::puzzles;
use sudoku::{SOLUTION, game, state};

/// Cell 0 is empty and 2, 3, 6 or 8 fit there, cell 1 is a given 4, and only
/// a 6 fits in cell 2.
fn givens() -> Grid {
    grid_from(
        "
        . 4 . | 7 . 9 | 1 5 .
        . . . | . 8 . | 7 4 .
        . . . | 5 . 4 | 2 . .
        . . . | . 7 2 | 4 . .
        5 8 1 | . 4 . | 9 2 7
        . . 4 | 9 5 . | . . .
        . . 2 | 6 . 3 | . . .
        . 7 8 | . 9 . | . . .
        . 9 3 | 8 . 7 | . 6 .",
    )
}

fn solution() -> Grid {
    grid_from(
        "
        2 4 6 | 7 3 9 | 1 5 8
        9 3 5 | 2 8 1 | 7 4 6
        8 1 7 | 5 6 4 | 2 9 3
        3 6 9 | 1 7 2 | 4 8 5
        5 8 1 | 3 4 6 | 9 2 7
        7 2 4 | 9 5 8 | 6 3 1
        4 5 2 | 6 1 3 | 8 7 9
        6 7 8 | 4 9 5 | 3 1 2
        1 9 3 | 8 2 7 | 5 6 4",
    )
}

fn start() -> GameState {
    GameState { givens: givens(), grid: givens(), solution: solution(), ..state::start_game(Level::Easy, 0, BTreeMap::new(), 0.0) }
}

fn at(cell: usize) -> Position {
    Position { row: cell / 9, col: cell % 9 }
}

fn select(state: &GameState, cell: usize) -> GameState {
    state::select(state, at(cell))
}

fn enter(state: &GameState, digit: u8) -> GameState {
    state::enter(&SOLUTION, state, digit, 1.0)
}

/// Writes the solution into every empty cell, the last one at now.
fn solve_all(state: &GameState, now: f64) -> GameState {
    let mut state = state.clone();
    for cell in (0..81).filter(|&cell| givens()[cell] == 0) {
        state = state::enter(&SOLUTION, &select(&state, cell), solution()[cell], now);
    }
    state
}

#[test]
fn grid_from_reads_what_draw_draws() {
    assert_eq!(grid_from(&draw(&givens())), givens());
    let drawn = draw(&givens());
    let lines: Vec<&str> = drawn.lines().collect();
    assert_eq!(lines[0], ". 4 . | 7 . 9 | 1 5 .");
    assert_eq!(lines[3], "------+-------+------");
}

#[test]
fn start_game_starts_the_puzzle_with_no_marks_and_nothing_selected() {
    let fresh = state::start_game(Level::Medium, 1, BTreeMap::new(), 0.0);
    assert_eq!(fresh.givens, grid_from(puzzles(Level::Medium)[1].0));
    assert_eq!(fresh.solution, grid_from(puzzles(Level::Medium)[1].1));
    assert_eq!(fresh.grid, fresh.givens);
    assert_eq!(fresh.marks.len(), 81);
    assert!(fresh.marks.iter().all(Vec::is_empty));
    assert_eq!(fresh.selected, None);
}

#[test]
fn writes_and_erases_digits_but_leaves_the_givens_alone() {
    let written = enter(&select(&start(), 0), 2);
    assert_eq!(written.grid[0], 2);
    assert_eq!(enter(&written, 0).grid[0], 0);
    let given = enter(&select(&start(), 1), 5);
    assert_eq!(given.grid[1], 4);
    assert_eq!(given.notice, Some(Notice::Given));
}

#[test]
fn does_nothing_with_a_digit_while_no_cell_is_selected() {
    assert_eq!(enter(&start(), 5), start());
}

#[test]
fn moves_the_selection_with_the_arrows_staying_on_the_grid() {
    let first = state::move_by(&start(), 1, 0);
    assert_eq!(first.selected, Some(Position { row: 0, col: 0 }));
    let moved = state::move_by(&state::move_by(&first, 1, 0), 0, -1);
    assert_eq!(moved.selected, Some(Position { row: 1, col: 0 }));
    assert_eq!(state::move_by(&select(&start(), 80), 1, 1).selected, Some(Position { row: 8, col: 8 }));
}

#[test]
fn pencils_marks_in_and_out_but_only_in_empty_cells() {
    let mut marked = select(&state::toggle_pencil(&start()), 0);
    for digit in [2, 3, 8, 2] {
        marked = enter(&marked, digit);
    }
    assert_eq!(marked.marks[0], vec![3, 8]);
    assert_eq!(marked.grid[0], 0);
    assert_eq!(enter(&marked, 0).marks[0], Vec::<u8>::new());

    let filled = enter(&state::toggle_pencil(&enter(&select(&start(), 0), 2)), 3);
    assert!(filled.marks[0].is_empty());
    assert_eq!(filled.notice, Some(Notice::Filled));
}

#[test]
fn rubs_out_the_same_pencil_mark_around_a_new_digit() {
    // Cells 0 and 2 share row 0 with cell 4; cell 80 is far away.
    let mut marked = state::toggle_pencil(&start());
    for cell in [0, 2, 80] {
        marked = enter(&select(&marked, cell), 3);
    }
    let after = enter(&select(&state::toggle_pencil(&marked), 4), 3);
    assert!(after.marks[0].is_empty());
    assert!(after.marks[2].is_empty());
    assert_eq!(after.marks[80], vec![3]);
}

#[test]
fn fills_in_the_candidates_of_every_empty_cell_as_marks() {
    let filled = state::fill_marks(&SOLUTION, &start());
    assert_eq!(filled.marks[0], vec![2, 3, 6, 8]);
    assert_eq!(filled.marks[2], vec![6]);
    assert!(filled.marks[1].is_empty());
}

#[test]
fn gives_a_hint_where_only_one_digit_fits() {
    let after = state::hint(&SOLUTION, &start(), 1.0);
    assert_eq!(after.grid[2], 6);
    assert_eq!(after.hints, 1);
    assert_eq!(after.selected, Some(at(2)));
    assert_eq!(after.notice, Some(Notice::Hint { cell: 2, digit: 6 }));
    assert_eq!(describe(&after, &[]), "Hint: only 6 fits in row 1, column 3.");
}

#[test]
fn points_out_a_wrong_digit_before_it_gives_a_hint() {
    let wrong = enter(&select(&start(), 80), 1);
    let after = state::hint(&SOLUTION, &wrong, 1.0);
    assert_eq!(after.notice, Some(Notice::Wrong { cell: 80 }));
    assert_eq!(after.selected, Some(at(80)));
    assert_eq!(after.grid, wrong.grid);
    assert_eq!(describe(&after, &[]), "The 1 in row 9, column 9 doesn’t belong there.");
}

#[test]
fn says_so_when_no_cell_has_only_one_digit_left() {
    // Two pairs of cells could each take a 4 and a 6 either way round.
    let mut stuck = solution();
    for cell in [22, 23, 40, 41] {
        stuck[cell] = 0;
    }
    let after = state::hint(&SOLUTION, &GameState { grid: stuck, ..start() }, 1.0);
    assert_eq!(after.grid, stuck);
    assert_eq!(after.hints, 0);
    assert_eq!(after.notice, Some(Notice::Stuck));
}

#[test]
fn ends_a_solved_game_and_records_the_time_without_hints_as_the_best() {
    let done = solve_all(&start(), 65.0);
    assert_eq!(done.ended_at, Some(65.0));
    assert!(done.is_record);
    assert_eq!(done.best, BTreeMap::from([(Level::Easy, 65)]));
    assert_eq!(enter(&select(&done, 0), 0).grid, done.grid);
    assert_eq!(state::hint(&SOLUTION, &done, 70.0), done);
    assert_eq!(describe(&done, &[]), "Solved! Every row, column and box holds 1 to 9.");
}

#[test]
fn keeps_a_faster_best_time() {
    let done = solve_all(&GameState { best: BTreeMap::from([(Level::Easy, 50)]), ..start() }, 65.0);
    assert!(!done.is_record);
    assert_eq!(done.best, BTreeMap::from([(Level::Easy, 50)]));
}

#[test]
fn does_not_count_a_game_with_hints_for_the_best_time() {
    let done = solve_all(&state::hint(&SOLUTION, &start(), 1.0), 65.0);
    assert_eq!(done.ended_at, Some(65.0));
    assert!(!done.is_record);
    assert!(done.best.is_empty());
}

#[test]
fn shows_the_solution_when_the_player_gives_up() {
    let after = state::give_up(&SOLUTION, &enter(&select(&start(), 0), 3), 5.0);
    assert_eq!(after.shown, Some(solution()));
    assert_eq!(after.grid[0], 3);
    assert_eq!(after.ended_at, Some(5.0));
    assert!(after.best.is_empty());
    assert_eq!(enter(&select(&after, 2), 6).grid, after.grid);
    assert!(describe(&after, &[]).starts_with("Here’s the solution."));
}

#[test]
fn starts_a_new_game_and_keeps_the_best_times() {
    let best = BTreeMap::from([(Level::Hard, 300)]);
    let after = state::new_game(&GameState { best: best.clone(), ..start() }, Level::Hard, 2, 9.0);
    assert_eq!(after.level, Level::Hard);
    assert_eq!(after.givens, grid_from(puzzles(Level::Hard)[2].0));
    assert_eq!(after.started_at, 9.0);
    assert_eq!(after.best, best);
}

#[test]
fn pick_puzzle_picks_any_puzzle_of_the_level_but_the_last_one() {
    for random in [0.0, 0.3, 0.6, 0.999] {
        let number = state::pick_puzzle(Level::Medium, Some(3), random);
        assert_ne!(number, 3);
        assert!(number < puzzles(Level::Medium).len());
    }
}

#[test]
fn counts_whole_seconds_until_the_end_of_the_game() {
    assert_eq!(state::seconds_taken(&start(), 4.999), 4);
    assert_eq!(state::seconds_taken(&GameState { ended_at: Some(61.0), ..start() }, 99.0), 61);
}

#[test]
fn shows_minutes_and_seconds() {
    assert_eq!(state::format_time(0), "0:00");
    assert_eq!(state::format_time(65), "1:05");
    assert_eq!(state::format_time(600), "10:00");
}

#[test]
fn the_line_under_the_grid_describes_the_selected_cell() {
    assert_eq!(describe(&start(), &[]), "Pick a cell, then a digit.");
    assert_eq!(describe(&select(&start(), 0), &[]), "Row 1, column 1 is empty.");
    assert_eq!(describe(&select(&state::toggle_pencil(&start()), 0), &[]), "Row 1, column 1. Pencil is on: digits go in as marks.");
    assert_eq!(describe(&select(&start(), 1), &[]), "Row 1, column 2: 4, from the puzzle.");
    let clash = enter(&select(&start(), 0), 4);
    assert_eq!(describe(&clash, &game::conflicts(&clash.grid)), "Row 1, column 1: 4, and it clashes with another 4.");
}

#[test]
fn best_times_survive_only_when_they_make_sense() {
    kit::storage::use_memory();
    kit::storage::set("sudoku.best.easy", 65);
    kit::storage::set("sudoku.best.hard", -3);
    assert_eq!(load_best(), BTreeMap::from([(Level::Easy, 65)]));
}
