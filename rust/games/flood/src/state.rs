//! Puts the step functions together into a game that can be played.
//! Every function here takes the rules: the table of step functions.

use std::collections::BTreeMap;

use crate::Rules;
use crate::model::{Board, COLORS, CORNER, Cell, GameState, LastMove, MOVE_LIMITS, SIZE_NAMES, SIZES};

fn index_of(size: usize) -> usize {
    SIZES.iter().position(|&each| each == size).unwrap_or(1)
}

/// The most moves a board of this size may take.
pub fn move_limit(size: usize) -> u32 {
    MOVE_LIMITS[index_of(size)]
}

pub fn size_name(size: usize) -> &'static str {
    SIZE_NAMES[index_of(size)]
}

pub fn create_board(rules: &Rules, size: usize, random: &mut dyn FnMut() -> f64) -> Board {
    (rules.random_board)(size, COLORS, random)
}

pub fn is_on_board(board: &Board, cell: Cell) -> bool {
    cell.row < board.len() && cell.col < board[cell.row].len()
}

pub fn is_lost(rules: &Rules, state: &GameState) -> bool {
    !(rules.is_one_color)(&state.board) && (rules.moves_left)(state.moves, move_limit(state.size)) == 0
}

pub fn is_over(rules: &Rules, state: &GameState) -> bool {
    (rules.is_one_color)(&state.board) || is_lost(rules, state)
}

pub fn start_game(size: usize, board: Board, best: BTreeMap<usize, u32>) -> GameState {
    GameState { size, best, start: board.clone(), board, moves: 0, hint: None, last: None, is_record: false }
}

/// Floods the region with color. Its own color, or any after the end, does nothing.
pub fn pick(rules: &Rules, state: &GameState, color: u8) -> GameState {
    if color >= COLORS || is_over(rules, state) || color == (rules.color_at)(&state.board, CORNER) {
        return state.clone();
    }
    let cells = (rules.region)(&state.board);
    let board = (rules.recolor)(state.board.clone(), &cells, color);
    let moves = state.moves + 1;
    let is_record = (rules.is_one_color)(&board) && state.best.get(&state.size).is_none_or(|&best| moves < best);
    let mut best = state.best.clone();
    if is_record {
        best.insert(state.size, moves);
    }
    let gained = (rules.region)(&board).len() as i32 - cells.len() as i32;
    GameState { best, board, moves, hint: None, last: Some(LastMove { color, gained }), is_record, ..state.clone() }
}

/// Picks the color of the square at cell.
pub fn pick_at(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    if !is_on_board(&state.board, cell) {
        return state.clone();
    }
    pick(rules, state, (rules.color_at)(&state.board, cell))
}

pub fn show_hint(rules: &Rules, state: &GameState) -> GameState {
    if is_over(rules, state) {
        return state.clone();
    }
    GameState { hint: Some((rules.best_color)(&state.board)), ..state.clone() }
}

pub fn restart(state: &GameState) -> GameState {
    start_game(state.size, state.start.clone(), state.best.clone())
}

pub fn new_game(rules: &Rules, state: &GameState, size: usize, random: &mut dyn FnMut() -> f64) -> GameState {
    start_game(size, create_board(rules, size, random), state.best.clone())
}
