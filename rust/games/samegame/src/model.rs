//! The shapes of SameGame's data, and the numbers that define the game.

use std::collections::BTreeMap;

pub const COLS: usize = 15;
pub const ROWS: usize = 10;
pub const CLEAR_BONUS: u32 = 1000;
pub const COLOR_COUNTS: [u8; 3] = [3, 4, 5];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tile {
    pub id: u32,
    /// 0 is red, 1 yellow, 2 blue, 3 green and 4 purple.
    pub color: u8,
}

/// A position on the board. Column 0 is on the left, row 0 at the bottom.
/// They can be negative or too big: then there's no tile there.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// Tiles from bottom to top: column[0] lies on the floor.
pub type Column = Vec<Tile>;
/// Columns from left to right, so a tile is found at board[col][row].
pub type Board = Vec<Column>;

#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub board: Board,
    pub score: u32,
    /// Whether this turn ended the game with a new best score.
    pub is_record: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub colors: u8,
    /// The best score for each number of colors.
    pub best: BTreeMap<u8, u32>,
    /// Every earlier turn, oldest first.
    pub past: Vec<Turn>,
    pub present: Turn,
}
