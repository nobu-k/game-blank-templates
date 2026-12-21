//! The logic of Lights Out as small functions, in the order in which the
//! exercises in learn/lightsout build them up. Each is the solution to one exercise.

use crate::model::{Board, Cell};

/// Whether the light at cell is on. The cell has to be on the board.
pub fn is_lit(board: &Board, cell: Cell) -> bool {
    board[cell.row as usize][cell.col as usize]
}

/// The board with the light at cell switched. Cells off the board change nothing.
/// It owns the board, so it switches the light in place and gives the board back.
pub fn flip(mut board: Board, cell: Cell) -> Board {
    if cell.col < 0 || cell.row < 0 {
        return board;
    }
    let (col, row) = (cell.col as usize, cell.row as usize);
    if row < board.len() && col < board[row].len() {
        board[row][col] = !board[row][col];
    }
    board
}

/// The four cells that share an edge with this one, on the board or not.
pub fn neighbors_of(cell: Cell) -> Vec<Cell> {
    let Cell { col, row } = cell;
    vec![Cell { col: col - 1, row }, Cell { col: col + 1, row }, Cell { col, row: row - 1 }, Cell { col, row: row + 1 }]
}

/// The board with the light at cell and its neighbors switched.
pub fn press(board: Board, cell: Cell) -> Board {
    let mut board = flip(board, cell);
    for neighbor in neighbors_of(cell) {
        board = flip(board, neighbor);
    }
    board
}

/// How many lights on the whole board are on.
pub fn count_lit(board: &Board) -> usize {
    board.iter().flatten().filter(|&&lit| lit).count()
}

/// Whether every light is off.
pub fn is_solved(board: &Board) -> bool {
    count_lit(board) == 0
}

/// A size × size puzzle made by pressing presses random lights of a dark
/// board. Pressing the same lights again solves it, so it can always be solved.
/// Each call of random gives a number from 0 up to, but not including, 1.
pub fn random_puzzle(size: usize, presses: usize, random: &mut dyn FnMut() -> f64) -> Board {
    let mut board = vec![vec![false; size]; size];
    for _ in 0..presses {
        let col = (random() * size as f64) as i32;
        let row = (random() * size as f64) as i32;
        board = press(board, Cell { col, row });
    }
    board
}

/// The presses of one light-chasing pass: row by row from the top, press the
/// light below every light that is on. Afterwards only the bottom row is lit.
pub fn chase_hint(board: &Board) -> Vec<Cell> {
    let mut presses = Vec::new();
    let mut next = board.clone();
    for row in 0..board.len().saturating_sub(1) {
        for col in 0..board.len() {
            if is_lit(&next, Cell { col: col as i32, row: row as i32 }) {
                let below = Cell { col: col as i32, row: row as i32 + 1 };
                presses.push(below);
                next = press(next, below);
            }
        }
    }
    presses
}
