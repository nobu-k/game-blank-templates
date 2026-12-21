//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the table of step functions.

use std::collections::BTreeMap;

use kit::Random;

use crate::Rules;
use crate::model::{Board, Cell, GameState, Level, MAX_SECONDS, Phase, Square};

pub fn create_board(size: usize) -> Board {
    vec![vec![Square::default(); size]; size]
}

/// The board with mines on the given cells. Cells off the board are left out.
pub fn lay_mines(mut board: Board, mines: &[Cell]) -> Board {
    for mine in mines {
        if let Some(square) = board.get_mut(mine.row).and_then(|squares| squares.get_mut(mine.col)) {
            square.is_mine = true;
        }
    }
    board
}

/// Whole seconds from start to end, as the timer shows them.
pub fn seconds_between(start: Option<f64>, end: f64) -> u32 {
    let Some(start) = start else { return 0 };
    (end - start).floor().clamp(0.0, MAX_SECONDS as f64) as u32
}

/// The mines that have been revealed. If there are any, the game is lost.
fn revealed_mines(board: &Board) -> Vec<Cell> {
    let mut cells = Vec::new();
    for (row, squares) in board.iter().enumerate() {
        for (col, square) in squares.iter().enumerate() {
            if square.is_mine && square.is_revealed {
                cells.push(Cell { col, row });
            }
        }
    }
    cells
}

/// Puts a flag on every mine, as the game does when it is won.
pub fn flag_mines(mut board: Board) -> Board {
    for square in board.iter_mut().flatten() {
        if square.is_mine && !square.is_revealed {
            square.is_flagged = true;
        }
    }
    board
}

/// The square at cell, if the board has one there.
pub fn square_at(board: &Board, cell: Cell) -> Option<Square> {
    board.get(cell.row).and_then(|squares| squares.get(cell.col)).copied()
}

pub fn is_over(state: &GameState) -> bool {
    matches!(state.phase, Phase::Won | Phase::Lost)
}

pub fn start_game(level: Level, seed: u64, best: BTreeMap<&'static str, u32>) -> GameState {
    GameState {
        level,
        board: create_board(level.size),
        phase: Phase::Ready,
        seed,
        started_at: None,
        ended_at: None,
        exploded: Vec::new(),
        best,
        is_record: false,
    }
}

/// A click on a square at the time now, in seconds: digs a covered one, chords a revealed one.
pub fn open(rules: &Rules, state: &GameState, cell: Cell, now: f64) -> GameState {
    let Some(square) = square_at(&state.board, cell) else { return state.clone() };
    if is_over(state) || square.is_flagged {
        return state.clone();
    }

    // The mines go down only now, so the first square is never one of them.
    let level = state.level;
    let is_first = state.phase == Phase::Ready;
    let before = if is_first {
        let mut random = Random::seeded(state.seed);
        let mines = (rules.place_mines)(level.size, level.mines, cell, &mut || random.next_f64());
        lay_mines(state.board.clone(), &mines)
    } else {
        state.board.clone()
    };
    let board = if square.is_revealed { (rules.chord)(before.clone(), cell) } else { (rules.reveal_area)(before.clone(), cell) };
    if !is_first && board == before {
        return state.clone();
    }

    let started_at = if is_first { Some(now) } else { state.started_at };
    let exploded = revealed_mines(&board);
    if !exploded.is_empty() {
        return GameState {
            board: (rules.reveal_mines)(board),
            phase: Phase::Lost,
            started_at,
            ended_at: Some(now),
            exploded,
            ..state.clone()
        };
    }

    if (rules.is_won)(&board) {
        let seconds = seconds_between(started_at, now);
        let is_record = state.best.get(level.id).is_none_or(|&previous| seconds < previous);
        let mut best = state.best.clone();
        if is_record {
            best.insert(level.id, seconds);
        }
        return GameState { board: flag_mines(board), phase: Phase::Won, started_at, ended_at: Some(now), best, is_record, ..state.clone() };
    }

    GameState { board, phase: Phase::Playing, started_at, ..state.clone() }
}

/// A right-click on a square: plants a flag or takes it away.
pub fn flag(rules: &Rules, state: &GameState, cell: Cell) -> GameState {
    if is_over(state) || square_at(&state.board, cell).is_none() {
        return state.clone();
    }
    let board = (rules.toggle_flag)(state.board.clone(), cell);
    if board == state.board { state.clone() } else { GameState { board, ..state.clone() } }
}

pub fn new_game(state: &GameState, level: Level, seed: u64) -> GameState {
    start_game(level, seed, state.best.clone())
}
