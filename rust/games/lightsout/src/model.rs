//! The shapes of Lights Out's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// The board sizes to choose from: 3 × 3, 4 × 4 and the classic 5 × 5.
pub const SIZES: [usize; 3] = [3, 4, 5];
pub const DEFAULT_SIZE: usize = 5;

/// How many random presses on a dark board make a new puzzle, for each size.
pub const PUZZLE_PRESSES: [(usize, usize); 3] = [(3, 6), (4, 8), (5, 10)];

/// A position on the board. Column 0 is on the left, row 0 at the top.
/// They can be negative or too big: then the cell is off the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// Rows from top to bottom, each a Vec of lights from left to right: true
/// for a light that is on. So a light is found at board[row][col].
pub type Board = Vec<Vec<bool>>;

#[derive(Clone, Debug, PartialEq)]
pub struct Hint {
    /// The marked lights that haven't been pressed yet.
    pub cells: Vec<Cell>,
    /// Whether only the bottom row was lit, so the marks are in the top row.
    pub is_top_row: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub size: usize,
    /// The fewest presses that solved a puzzle of each size, once there is one.
    pub best: BTreeMap<usize, u32>,
    /// The puzzle as it was dealt, for Restart.
    pub start: Board,
    pub board: Board,
    pub presses: u32,
    /// What the Hint button marked, or None when nothing is marked.
    pub hint: Option<Hint>,
    /// Whether the board was just solved in fewer presses than ever before.
    pub is_record: bool,
}
