//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the table
//! of step functions.

use std::collections::BTreeMap;

use crate::Rules;
use crate::grids::grid_from;
use crate::model::{GameState, Level, Marks, Notice, Position};
use crate::puzzles::puzzles;

pub fn cell_at(position: Position) -> usize {
    position.row * 9 + position.col
}

/// The row and column of a cell. Worked out here rather than with the
/// learner's row_of and col_of, so the selection always stays on the grid.
pub fn position_of(cell: usize) -> Position {
    let cell = cell.min(80);
    Position { row: cell / 9, col: cell % 9 }
}

/// A random puzzle of the level, other than the one played last. random is
/// from 0 up to, but not including, 1.
pub fn pick_puzzle(level: Level, last: Option<usize>, random: f64) -> usize {
    let choices: Vec<usize> = (0..puzzles(level).len()).filter(|number| Some(*number) != last).collect();
    choices[((random * choices.len() as f64) as usize).min(choices.len() - 1)]
}

/// A new game of the given puzzle, begun at the time now, in seconds.
pub fn start_game(level: Level, number: usize, best: BTreeMap<Level, u32>, now: f64) -> GameState {
    let (givens, solution) = puzzles(level)[number];
    GameState {
        level,
        number,
        givens: grid_from(givens),
        solution: grid_from(solution),
        grid: grid_from(givens),
        marks: vec![Vec::new(); 81],
        selected: None,
        pencil: false,
        hints: 0,
        started_at: now,
        ended_at: None,
        shown: None,
        best,
        is_record: false,
        notice: None,
    }
}

pub fn is_over(state: &GameState) -> bool {
    state.ended_at.is_some()
}

/// Whole seconds from the start of the game until it ended, or until now.
pub fn seconds_taken(state: &GameState, now: f64) -> u32 {
    (state.ended_at.unwrap_or(now) - state.started_at).floor().max(0.0) as u32
}

/// Whole seconds as minutes and seconds, such as 4:05.
pub fn format_time(seconds: u32) -> String {
    format!("{}:{:02}", seconds / 60, seconds % 60)
}

fn with_marks(all: &[Marks], cell: usize, marks: Marks) -> Vec<Marks> {
    let mut all = all.to_vec();
    all[cell] = marks;
    all
}

/// The state with digit in cell. The same digit goes from the pencil marks of
/// the cell's peers, and a solved grid ends the game.
pub fn place(rules: &Rules, state: &GameState, cell: usize, digit: u8, now: f64) -> GameState {
    let grid = (rules.set_value)(state.grid, cell, digit);
    let around = (rules.peers)(cell);
    let marks = state
        .marks
        .iter()
        .enumerate()
        .map(|(other, each)| {
            if digit != 0 && around.contains(&other) && each.contains(&digit) {
                each.iter().copied().filter(|&mark| mark != digit).collect()
            } else {
                each.clone()
            }
        })
        .collect();
    let next = GameState { grid, marks, notice: None, ..state.clone() };
    if !(rules.is_solved)(&grid) {
        return next;
    }

    let seconds = seconds_taken(state, now);
    let is_record = state.hints == 0 && state.best.get(&state.level).is_none_or(|&best| seconds < best);
    let mut best = state.best.clone();
    if is_record {
        best.insert(state.level, seconds);
    }
    GameState { ended_at: Some(now), is_record, best, ..next }
}

pub fn select(state: &GameState, position: Position) -> GameState {
    GameState { selected: Some(position), notice: None, ..state.clone() }
}

/// Moves the selection by rows and cols, staying on the grid. Without one,
/// selects the top left cell.
pub fn move_by(state: &GameState, rows: i32, cols: i32) -> GameState {
    let step = |value: usize, by: i32| (value as i32 + by).clamp(0, 8) as usize;
    let selected = match state.selected {
        Some(from) => Position { row: step(from.row, rows), col: step(from.col, cols) },
        None => Position { row: 0, col: 0 },
    };
    GameState { selected: Some(selected), notice: None, ..state.clone() }
}

/// Writes or pencils in a digit in the selected cell. A 0 erases it.
pub fn enter(rules: &Rules, state: &GameState, digit: u8, now: f64) -> GameState {
    let Some(selected) = state.selected else { return state.clone() };
    if is_over(state) {
        return state.clone();
    }
    let cell = cell_at(selected);
    if state.givens[cell] != 0 {
        return GameState { notice: Some(Notice::Given), ..state.clone() };
    }
    if digit == 0 && state.grid[cell] == 0 {
        return GameState { marks: with_marks(&state.marks, cell, Vec::new()), notice: None, ..state.clone() };
    }
    if digit != 0 && state.pencil {
        if state.grid[cell] != 0 {
            return GameState { notice: Some(Notice::Filled), ..state.clone() };
        }
        let marks = (rules.toggle_mark)(state.marks[cell].clone(), digit);
        return GameState { marks: with_marks(&state.marks, cell, marks), notice: None, ..state.clone() };
    }
    place(rules, state, cell, digit, now)
}

pub fn toggle_pencil(state: &GameState) -> GameState {
    GameState { pencil: !state.pencil, notice: None, ..state.clone() }
}

/// Pencils the digits that fit into every empty cell.
pub fn fill_marks(rules: &Rules, state: &GameState) -> GameState {
    if is_over(state) {
        return state.clone();
    }
    let marks = (0..81).map(|cell| if state.grid[cell] == 0 { (rules.candidates)(&state.grid, cell) } else { state.marks[cell].clone() }).collect();
    GameState { marks, notice: None, ..state.clone() }
}

pub fn hint(rules: &Rules, state: &GameState, now: f64) -> GameState {
    if is_over(state) {
        return state.clone();
    }
    // A wrong digit would lead the hint astray, so point that out first.
    if let Some(wrong) = (0..81).find(|&cell| state.grid[cell] != 0 && state.grid[cell] != state.solution[cell]) {
        return GameState {
            hints: state.hints + 1,
            selected: Some(position_of(wrong)),
            notice: Some(Notice::Wrong { cell: wrong }),
            ..state.clone()
        };
    }
    let Some(single) = (rules.single_candidate)(&state.grid) else {
        return GameState { notice: Some(Notice::Stuck), ..state.clone() };
    };
    let hinted = GameState { hints: state.hints + 1, ..state.clone() };
    let next = place(rules, &hinted, single.cell, single.digit, now);
    GameState {
        selected: Some(position_of(single.cell)),
        notice: Some(Notice::Hint { cell: single.cell, digit: single.digit }),
        ..next
    }
}

/// Shows the solver's solution and ends the game.
pub fn give_up(rules: &Rules, state: &GameState, now: f64) -> GameState {
    if is_over(state) {
        return state.clone();
    }
    match (rules.solve)(&state.givens) {
        Some(shown) => GameState { shown: Some(shown), ended_at: Some(now), notice: None, ..state.clone() },
        None => GameState { notice: Some(Notice::NoSolution), ..state.clone() },
    }
}

pub fn new_game(state: &GameState, level: Level, number: usize, now: f64) -> GameState {
    start_game(level, number, state.best.clone(), now)
}
