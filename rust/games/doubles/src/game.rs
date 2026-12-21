//! The logic of Doubles as small functions, in the order in which the
//! exercises in learn/doubles build them up. Each is the solution to one exercise.

use crate::model::{Board, Cell, Direction, GameState, MergedRow, Moved, Row};

/// Every empty square, row by row from the top, and left to right in a row.
pub fn empty_cells(board: &Board) -> Vec<Cell> {
    let mut cells = Vec::new();
    for (row, line) in board.iter().enumerate() {
        for (col, &value) in line.iter().enumerate() {
            if value == 0 {
                cells.push(Cell { row, col });
            }
        }
    }
    cells
}

/// The board with a new tile on a random empty square: a 2, or a 4 about one
/// time in ten. A full board stays as it is. It owns the board, so it puts the
/// tile straight on it. random gives numbers from 0 up to, but not including, 1.
pub fn add_random_tile(mut board: Board, random: &mut dyn FnMut() -> f64) -> Board {
    let cells = empty_cells(&board);
    if cells.is_empty() {
        return board;
    }
    let cell = cells[(random() * cells.len() as f64) as usize];
    board[cell.row][cell.col] = if random() < 0.9 { 2 } else { 4 };
    board
}

/// The row with its tiles packed to the left, in the same order.
pub fn slide_row(row: &[u32]) -> Row {
    let mut tiles: Row = row.iter().copied().filter(|&value| value != 0).collect();
    tiles.resize(row.len(), 0);
    tiles
}

/// A packed row with each pair of equal neighbors merged, from the left, each
/// tile at most once, then packed again. Every merged tile scores its number.
pub fn merge_row(row: &[u32]) -> MergedRow {
    let mut result = row.to_vec();
    let mut points = 0;
    for index in 0..result.len().saturating_sub(1) {
        if result[index] != 0 && result[index] == result[index + 1] {
            result[index] *= 2;
            result[index + 1] = 0;
            points += result[index];
        }
    }
    MergedRow { row: slide_row(&result), points }
}

/// Every row slid and merged to the left, and the points of all of them.
pub fn move_left(board: &Board) -> Moved {
    let mut rows = Vec::new();
    let mut points = 0;
    for row in board {
        let merged = merge_row(&slide_row(row));
        rows.push(merged.row);
        points += merged.points;
    }
    Moved { board: rows, points }
}

/// The board turned a quarter turn clockwise: the left column becomes the top row.
pub fn rotate(board: &Board) -> Board {
    (0..board.len()).map(|index| board.iter().rev().map(|row| row[index]).collect()).collect()
}

/// Turns the board until direction points left, moves left, and turns it back.
/// (It would be called move, but Rust keeps that word for itself.)
pub fn move_tiles(board: &Board, direction: Direction) -> Moved {
    let turns = match direction {
        Direction::Left => 0,
        Direction::Down => 1,
        Direction::Right => 2,
        Direction::Up => 3,
    };
    let mut turned = board.clone();
    for _ in 0..turns {
        turned = rotate(&turned);
    }
    let moved = move_left(&turned);
    let mut result = moved.board;
    for _ in turns..4 {
        result = rotate(&result);
    }
    Moved { board: result, points: moved.points }
}

/// Whether some move would still change the board.
pub fn can_move(board: &Board) -> bool {
    !empty_cells(board).is_empty() || move_left(board).points > 0 || move_left(&rotate(board)).points > 0
}

/// The highest number on the board, or 0 if it is empty.
pub fn highest_tile(board: &Board) -> u32 {
    board.iter().flatten().copied().max().unwrap_or(0)
}

/// The state before the last move, or the same state if there is none to take back.
pub fn undo(mut state: GameState) -> GameState {
    if let Some(previous) = state.previous.take() {
        state.present = previous;
    }
    state
}
