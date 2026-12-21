use std::collections::BTreeMap;

use kit::Random;
use nonogram::grids::{draw, grid_from};
use nonogram::model::{Cell, Clues, GameState, Kind, MAX_SECONDS, Mark, SIZES, Tool};
use nonogram::pictures::{picture, pictures};
use nonogram::solver::solve_by_lines;
use nonogram::{SOLUTION as RULES, state};

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

/// A puzzle with these clues, its grid drawn as in grids.rs.
fn playing(drawing: &str, clues: Clues, best: &[(usize, u32)]) -> GameState {
    let grid = grid_from(drawing);
    GameState { size: grid.len(), grid, clues, ..state::start_game(&RULES, 5, Kind::Picture, 1, best.iter().copied().collect(), None) }
}

/// Clicks each cell once with the fill tool.
fn fill_all(state: &GameState, cells: &[Cell], now: f64) -> GameState {
    cells.iter().fold(state.clone(), |state, cell| state::release(&RULES, &state::press(&RULES, &state, *cell, Tool::Fill, now), now))
}

fn row_drawing(state: &GameState, row: usize) -> String {
    draw(&state.grid).lines().nth(row).unwrap().to_owned()
}

// The pictures

#[test]
fn every_picture_is_square_and_has_one_answer_that_line_logic_finds() {
    for size in SIZES {
        for number in 0..pictures(size).len() {
            let picture = picture(size, number);
            assert_eq!(picture.grid.len(), size, "{}", picture.name);
            assert!(picture.grid.iter().all(|line| line.len() == size), "{}", picture.name);
            assert!(!picture.grid.iter().flatten().any(|mark| *mark == Mark::Crossed), "{}", picture.name);
            assert_eq!(solve_by_lines(&state::clues_for(&RULES, &picture.grid), size), Some(picture.grid.clone()), "{}", picture.name);
        }
    }
}

#[test]
fn every_size_has_several_different_pictures() {
    for size in SIZES {
        let all: Vec<_> = (0..pictures(size).len()).map(|number| picture(size, number)).collect();
        assert!(all.len() >= 5);
        for (index, one) in all.iter().enumerate() {
            for other in &all[index + 1..] {
                assert_ne!(one.name, other.name);
                assert_ne!(one.grid, other.grid);
            }
        }
    }
}

#[test]
fn the_solver_gives_up_on_puzzles_that_need_guessing_or_cant_be_solved() {
    let clues = |rows: Vec<Vec<usize>>, columns: Vec<Vec<usize>>| Clues { rows, columns };
    assert_eq!(solve_by_lines(&clues(vec![vec![1], vec![1]], vec![vec![1], vec![1]]), 2), None);
    assert_eq!(solve_by_lines(&clues(vec![vec![3], vec![]], vec![vec![1], vec![1]]), 2), None);
    assert_eq!(solve_by_lines(&clues(vec![vec![2], vec![1]], vec![vec![2], vec![1]]), 2), Some(grid_from("# #\n# .")));
    // Runs of 0 can't be placed.
    assert_eq!(solve_by_lines(&clues(vec![vec![0], vec![]], vec![vec![], vec![]]), 2), None);
}

#[test]
fn clues_come_from_the_runs_of_each_row_and_column() {
    let heart = picture(5, 0);
    assert_eq!(heart.name, "a heart");
    let clues = state::clues_for(&RULES, &heart.grid);
    assert_eq!(clues.rows, vec![vec![1, 1], vec![5], vec![5], vec![3], vec![1]]);
    assert_eq!(clues.columns, vec![vec![2], vec![4], vec![4], vec![4], vec![2]]);
}

#[test]
fn a_random_puzzle_needs_no_guessing_and_the_same_seed_gives_the_same_one() {
    for seed in 0..5 {
        for size in SIZES {
            let mut generator = Random::seeded(seed);
            let picture = state::random_puzzle(&RULES, size, &mut || generator.next_f64());
            assert_eq!(picture.len(), size);
            assert_eq!(solve_by_lines(&state::clues_for(&RULES, &picture), size), Some(picture));
        }
    }
    let first = state::start_game(&RULES, 10, Kind::Random, 7, BTreeMap::new(), None);
    let again = state::start_game(&RULES, 10, Kind::Random, 7, BTreeMap::new(), None);
    assert_eq!((&first.clues, first.color), (&again.clues, again.color));
    assert_eq!((first.name, first.number), (None, None));
}

#[test]
fn fit_makes_any_grid_the_right_size() {
    assert_eq!(state::fit(&Vec::new(), 2), state::empty_grid(2));
    assert_eq!(state::fit(&grid_from("# # #\n# . #\n. . ."), 2), grid_from("# #\n# ."));
}

// Strokes

#[test]
fn paint_marks_only_the_cells_that_held_the_first_mark() {
    let grid = grid_from("# . x .");
    let line = (RULES.paint_line)(cell(0, 0), cell(3, 0));
    assert_eq!(draw(&state::paint(&grid, &line, Mark::Empty, Mark::Filled)), "# # x #");
    assert_eq!(draw(&state::paint(&grid, &[cell(0, 0), cell(2, 0), cell(-1, 0), cell(9, 9)], Mark::Filled, Mark::Crossed)), "x . x .");
}

#[test]
fn the_tools_go_round_or_cross_out() {
    let marks = [Mark::Empty, Mark::Filled, Mark::Crossed];
    assert_eq!(marks.map(|mark| state::mark_for(&RULES, Tool::Fill, mark)), [Mark::Filled, Mark::Crossed, Mark::Empty]);
    assert_eq!(marks.map(|mark| state::mark_for(&RULES, Tool::Cross, mark)), [Mark::Crossed, Mark::Crossed, Mark::Empty]);
}

#[test]
fn a_drag_paints_a_straight_line_and_undo_takes_it_back_in_one_go() {
    let start = state::start_game(&RULES, 5, Kind::Picture, 3, BTreeMap::new(), None);
    let mut state = state::press(&RULES, &start, cell(1, 1), Tool::Fill, 2.0);
    assert_eq!(state.started_at, Some(2.0));
    state = state::drag(&RULES, &state, cell(3, 2));
    assert_eq!(row_drawing(&state, 1), ". # # # .");
    // Going further down than sideways turns the line into a column.
    state = state::drag(&RULES, &state, cell(2, 4));
    assert_eq!(state.grid.iter().map(|line| line[1]).collect::<Vec<_>>(), [Mark::Empty, Mark::Filled, Mark::Filled, Mark::Filled, Mark::Filled]);
    assert_eq!(row_drawing(&state, 1), ". # . . .");
    state = state::release(&RULES, &state, 3.0);
    assert!(state.stroke.is_none());
    assert_eq!(state.past.len(), 1);
    assert_eq!(state::undo(&state).grid, start.grid);
    assert!(state::undo(&state).past.is_empty());
}

#[test]
fn a_stroke_from_a_filled_square_clears_only_filled_squares() {
    let state = fill_all(&state::start_game(&RULES, 5, Kind::Picture, 3, BTreeMap::new(), None), &[cell(0, 0), cell(2, 0)], 1.0);
    let state = state::release(&RULES, &state::press(&RULES, &state, cell(4, 0), Tool::Cross, 1.0), 1.0);
    let state = state::drag(&RULES, &state::press(&RULES, &state, cell(0, 0), Tool::Fill, 1.0), cell(4, 0));
    assert_eq!(row_drawing(&state, 0), "x . x . x");
}

#[test]
fn a_stroke_that_changes_nothing_leaves_nothing_to_undo() {
    let start = state::start_game(&RULES, 5, Kind::Picture, 3, BTreeMap::new(), None);
    let crossed = state::release(&RULES, &state::press(&RULES, &start, cell(0, 0), Tool::Cross, 1.0), 1.0);
    assert_eq!(crossed.past.len(), 1);
    // Crossing out a cross takes it away again.
    let back = state::release(&RULES, &state::press(&RULES, &crossed, cell(0, 0), Tool::Cross, 1.0), 1.0);
    assert_eq!(back.grid, start.grid);
    assert_eq!(back.past.len(), 2);
    // A drag that comes back to where it began still marks its first square.
    let mut state = state::press(&RULES, &start, cell(0, 0), Tool::Fill, 1.0);
    state = state::drag(&RULES, &state, cell(3, 0));
    state = state::drag(&RULES, &state, cell(0, 0));
    assert_eq!(row_drawing(&state, 0), "# . . . .");
}

#[test]
fn clear_empties_the_grid_and_can_be_undone() {
    let state = fill_all(&state::start_game(&RULES, 5, Kind::Picture, 3, BTreeMap::new(), None), &[cell(1, 1)], 1.0);
    let cleared = state::clear(&state);
    assert_eq!(cleared.grid, state::empty_grid(5));
    assert_eq!(state::clear(&cleared), cleared);
    assert_eq!(state::undo(&cleared).grid, state.grid);
}

// Solving

#[test]
fn solving_stops_the_clock_and_keeps_the_best_time() {
    let clues = state::clues_for(&RULES, &grid_from(". #\n# #"));
    let start = playing(". .\n. .", clues.clone(), &[]);
    let state = fill_all(&start, &[cell(1, 0), cell(0, 1)], 3.0);
    assert_eq!(state.ended_at, None);
    let state = fill_all(&state, &[cell(1, 1)], 70.9);
    assert_eq!(state.ended_at, Some(70.9));
    assert!(state.is_record);
    assert_eq!(state.best, BTreeMap::from([(2, 67)]));
    // Nothing happens after the end.
    assert_eq!(state::press(&RULES, &state, cell(0, 0), Tool::Fill, 80.0), state);
    assert_eq!(state::undo(&state), state);
    assert_eq!(state::clear(&state), state);

    let slower = fill_all(&playing(". .\n. .", clues, &[(2, 10)]), &[cell(1, 0), cell(0, 1)], 1.0);
    let slower = fill_all(&slower, &[cell(1, 1)], 30.0);
    assert!(slower.ended_at.is_some());
    assert!(!slower.is_record);
    assert_eq!(slower.best, BTreeMap::from([(2, 10)]));
}

#[test]
fn any_grid_that_fits_the_clues_counts_and_crosses_dont_matter() {
    let diagonal = Clues { rows: vec![vec![1], vec![1]], columns: vec![vec![1], vec![1]] };
    let state = fill_all(&playing("x .\n. x", diagonal, &[]), &[cell(1, 0), cell(0, 1)], 1.0);
    assert!(state.ended_at.is_some());
}

#[test]
fn seconds_count_whole_seconds_up_to_99_59() {
    assert_eq!(state::seconds_between(None, 5.0), 0);
    assert_eq!(state::seconds_between(Some(1.0), 2.999), 1);
    assert_eq!(state::seconds_between(Some(3.0), 1.0), 0);
    assert_eq!(state::seconds_between(Some(0.0), 10_000.0), MAX_SECONDS);
    assert_eq!([0, 65, MAX_SECONDS].map(state::format_time), ["0:00", "1:05", "99:59"]);
}

#[test]
fn new_game_never_repeats_the_picture_just_played_and_keeps_the_best() {
    for seed in 0..30 {
        let state = state::start_game(&RULES, 5, Kind::Picture, seed, BTreeMap::from([(5, 40)]), None);
        let following = state::new_game(&RULES, &state, 5, Kind::Picture, seed + 100);
        assert_ne!(following.number, state.number);
        assert_eq!(following.best, BTreeMap::from([(5, 40)]));
        assert_eq!(following.grid, state::empty_grid(5));
    }
    let bigger = state::new_game(&RULES, &state::start_game(&RULES, 5, Kind::Picture, 1, BTreeMap::new(), None), 10, Kind::Picture, 2);
    assert_eq!((bigger.size, bigger.grid.len(), bigger.clues.rows.len()), (10, 10, 10));
}
