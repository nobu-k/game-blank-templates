//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step takes the rules: the table of step functions.

use std::collections::BTreeMap;

use crate::Rules;
use crate::model::{Board, Cell, GameState, Hint, PUZZLE_PRESSES};

pub fn is_on_board(board: &Board, cell: Cell) -> bool {
    cell.row >= 0 && cell.col >= 0 && board.get(cell.row as usize).is_some_and(|lights| (cell.col as usize) < lights.len())
}

/// The lights a press on cell switches: that one and its neighbors.
pub fn cells_switched_by(rules: &Rules, board: &Board, cell: Cell) -> Vec<Cell> {
    std::iter::once(cell).chain((rules.neighbors_of)(cell)).filter(|each| is_on_board(board, *each)).collect()
}

pub fn press_all(rules: &Rules, board: Board, cells: &[Cell]) -> Board {
    cells.iter().fold(board, |board, cell| (rules.press)(board, *cell))
}

fn presses_for(size: usize) -> usize {
    PUZZLE_PRESSES.iter().find(|(each, _)| *each == size).map_or(size * 2, |(_, presses)| *presses)
}

/// A new puzzle with at least one light on.
/// Each call of random gives a number from 0 up to, but not including, 1.
pub fn create_puzzle(rules: &Rules, size: usize, random: &mut dyn FnMut() -> f64) -> Board {
    let mut board = (rules.random_puzzle)(size, presses_for(size), random);
    // Random presses can cancel each other out. A few tries are plenty.
    for _ in 1..10 {
        if !(rules.is_solved)(&board) {
            break;
        }
        board = (rules.random_puzzle)(size, presses_for(size), random);
    }
    board
}

/// Once only the bottom row is lit, chasing can't move the lights any further.
/// This tries every choice of lights to press in the top row, and returns the
/// smallest one after which one more chasing pass switches every light off.
fn top_row_presses(rules: &Rules, board: &Board) -> Vec<Cell> {
    let width = board.first().map_or(0, Vec::len).min(16);
    let mut choices: Vec<Vec<Cell>> = (1..1u32 << width)
        .map(|bits| (0..width).filter(|col| bits & (1 << col) != 0).map(|col| Cell { col: col as i32, row: 0 }).collect())
        .collect();
    choices.sort_by_key(Vec::len);
    choices
        .into_iter()
        .find(|presses| {
            let next = press_all(rules, board.clone(), presses);
            let chase = (rules.chase_hint)(&next);
            (rules.is_solved)(&press_all(rules, next, &chase))
        })
        .unwrap_or_default()
}

/// What the Hint button marks: the next chasing pass, or top-row presses.
pub fn hint_for(rules: &Rules, board: &Board) -> Hint {
    if (rules.is_solved)(board) {
        return Hint { cells: Vec::new(), is_top_row: false };
    }
    let pass = (rules.chase_hint)(board);
    if !pass.is_empty() {
        return Hint { cells: pass, is_top_row: false };
    }
    Hint { cells: top_row_presses(rules, board), is_top_row: true }
}

pub fn start_game(size: usize, board: Board, best: BTreeMap<usize, u32>) -> GameState {
    GameState { size, best, start: board.clone(), board, presses: 0, hint: None, is_record: false }
}

/// The hint after pressing cell. The order of presses doesn't matter, so
/// pressing a marked light keeps the other marks. Any other press ends the hint.
fn hint_after(hint: &Option<Hint>, cell: Cell) -> Option<Hint> {
    let hint = hint.as_ref().filter(|hint| hint.cells.contains(&cell))?;
    let cells: Vec<Cell> = hint.cells.iter().copied().filter(|each| *each != cell).collect();
    if cells.is_empty() { None } else { Some(Hint { cells, is_top_row: hint.is_top_row }) }
}

/// The state after pressing the light at cell, if the game takes presses.
pub fn press_light(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    if (rules.is_solved)(&state.board) || !is_on_board(&state.board, cell) {
        return state.clone();
    }
    let board = (rules.press)(state.board.clone(), cell);
    let presses = state.presses + 1;
    let is_record = (rules.is_solved)(&board) && state.best.get(&state.size).is_none_or(|best| presses < *best);
    let mut best = state.best.clone();
    if is_record {
        best.insert(state.size, presses);
    }
    GameState { best, board, presses, hint: hint_after(&state.hint, cell), is_record, ..state.clone() }
}

pub fn show_hint(rules: &Rules, state: &GameState) -> GameState {
    GameState { hint: Some(hint_for(rules, &state.board)), ..state.clone() }
}

pub fn restart(state: &GameState) -> GameState {
    start_game(state.size, state.start.clone(), state.best.clone())
}

pub fn new_game(rules: &Rules, state: &GameState, size: usize, random: &mut dyn FnMut() -> f64) -> GameState {
    start_game(size, create_puzzle(rules, size, random), state.best.clone())
}
