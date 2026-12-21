//! Puts the step functions together into a game that can be played.
//! Every function here takes the rules: the table of step functions.

use std::collections::BTreeMap;

use kit::Random;

use crate::Rules;
use crate::model::{Board, CLEAR_BONUS, COLS, Cell, GameState, ROWS, Tile, Turn};

pub fn create_board(rules: &Rules, colors: u8, random: &mut Random) -> Board {
    (0..COLS)
        .map(|col| {
            (0..ROWS)
                .map(|row| Tile { id: (col * ROWS + row) as u32, color: (rules.random_color)(colors, random.next_f64()) })
                .collect()
        })
        .collect()
}

pub fn remove_tiles(rules: &Rules, board: &Board, tiles: &[Tile]) -> Board {
    (rules.close_gaps)(board.iter().map(|column| (rules.remove_from_column)(column, tiles)).collect())
}

pub fn start_game(colors: u8, board: Board, best: BTreeMap<u8, u32>) -> GameState {
    GameState { colors, best, past: Vec::new(), present: Turn { board, score: 0, is_record: false } }
}

pub fn remove(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    let group = (rules.group_at)(&state.present.board, cell);
    if !(rules.is_removable)(&group) {
        return state.clone();
    }
    let board = remove_tiles(rules, &state.present.board, &group);
    let bonus = if board.is_empty() { CLEAR_BONUS } else { 0 };
    let score = state.present.score + (rules.group_score)(group.len()) + bonus;
    let is_record = !(rules.has_moves)(&board) && score > state.best.get(&state.colors).copied().unwrap_or(0);
    let mut best = state.best.clone();
    if is_record {
        best.insert(state.colors, score);
    }
    let mut past = state.past.clone();
    past.push(state.present.clone());
    GameState { colors: state.colors, best, past, present: Turn { board, score, is_record } }
}

pub fn restart(state: &GameState) -> GameState {
    let present = state.past.first().unwrap_or(&state.present).clone();
    GameState { past: Vec::new(), present, ..state.clone() }
}

pub fn new_game(rules: &Rules, state: &GameState, colors: u8, random: &mut Random) -> GameState {
    start_game(colors, create_board(rules, colors, random), state.best.clone())
}
