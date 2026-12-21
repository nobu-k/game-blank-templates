//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{Board, Cell, Direction, GameState, SIZE, TARGET, Turn};

pub fn empty_board() -> Board {
    vec![vec![0; SIZE]; SIZE]
}

/// A new game's board: two tiles on random squares.
pub fn create_board(rules: &Rules, random: &mut dyn FnMut() -> f64) -> Board {
    let board = (rules.add_random_tile)(empty_board(), random);
    (rules.add_random_tile)(board, random)
}

pub fn start_game(board: Board, best: u32, round: u32) -> GameState {
    GameState {
        best,
        best_before: best,
        previous: None,
        present: Turn { board, score: 0, direction: None, added: None },
        keep_going: false,
        blocked: None,
        undone: false,
        round,
    }
}

/// The number on a square, or 0 off the board.
pub fn value_at(board: &Board, row: usize, col: usize) -> u32 {
    board.get(row).and_then(|line| line.get(col)).copied().unwrap_or(0)
}

/// The first square that is empty in before and has a tile in after.
pub fn find_added(before: &Board, after: &Board) -> Option<Cell> {
    for (row, line) in after.iter().enumerate() {
        for (col, &value) in line.iter().enumerate() {
            if value_at(before, row, col) == 0 && value != 0 {
                return Some(Cell { row, col });
            }
        }
    }
    None
}

pub fn is_over(rules: &Rules, state: &GameState) -> bool {
    !(rules.can_move)(&state.present.board)
}

pub fn made_target(rules: &Rules, state: &GameState) -> bool {
    (rules.highest_tile)(&state.present.board) >= TARGET
}

/// Whether the game waits for the player to choose to keep going after the target.
pub fn is_waiting(rules: &Rules, state: &GameState) -> bool {
    made_target(rules, state) && !state.keep_going && !is_over(rules, state)
}

/// Whether this game beat the best score from before it began.
pub fn is_record(state: &GameState) -> bool {
    state.present.score > state.best_before
}

pub fn move_tiles(rules: &Rules, state: &GameState, direction: Direction, random: &mut dyn FnMut() -> f64) -> GameState {
    if is_over(rules, state) || is_waiting(rules, state) {
        return state.clone();
    }
    let present = &state.present;
    let moved = (rules.move_tiles)(&present.board, direction);
    if moved.board == present.board {
        return GameState { blocked: Some(direction), ..state.clone() };
    }
    let board = (rules.add_random_tile)(moved.board.clone(), random);
    let score = present.score.saturating_add(moved.points);
    GameState {
        best: state.best.max(score),
        previous: Some(present.clone()),
        present: Turn { added: find_added(&moved.board, &board), board, score, direction: Some(direction) },
        blocked: None,
        undone: false,
        ..state.clone()
    }
}

pub fn undo(rules: &Rules, state: &GameState) -> GameState {
    let after = (rules.undo)(state.clone());
    if after == *state { after } else { GameState { undone: true, blocked: None, ..after } }
}

pub fn keep_going(state: &GameState) -> GameState {
    GameState { keep_going: true, ..state.clone() }
}

pub fn new_game(rules: &Rules, state: &GameState, random: &mut dyn FnMut() -> f64) -> GameState {
    start_game(create_board(rules, random), state.best, state.round + 1)
}
