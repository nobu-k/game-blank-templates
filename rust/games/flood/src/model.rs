//! The shapes of Flood's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// How many colors there are: 0 red, 1 yellow, 2 blue, 3 green, 4 purple and 5 white.
pub const COLORS: u8 = 6;

/// Squares across and down on the small, medium and large boards.
pub const SIZES: [usize; 3] = [10, 14, 18];
pub const DEFAULT_SIZE: usize = 14;
pub const SIZE_NAMES: [&str; 3] = ["Small", "Medium", "Large"];
/// The most moves a board of each size may take, in the order of SIZES.
pub const MOVE_LIMITS: [u32; 3] = [19, 25, 32];

/// A position on the board. Column 0 is on the left, row 0 at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: usize,
    pub row: usize,
}

/// Rows from top to bottom, each a Vec of colors from left to right. So the
/// color of a square is found at board[row][col]. Boards are square: as many
/// rows as columns.
pub type Board = Vec<Vec<u8>>;

/// Where the player's region starts: the top-left square.
pub const CORNER: Cell = Cell { col: 0, row: 0 };

/// What the last move did, for the line under the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastMove {
    pub color: u8,
    /// How many squares joined the region.
    pub gained: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub size: usize,
    /// The fewest moves that filled a board of each size, once there is one.
    pub best: BTreeMap<usize, u32>,
    /// The board as it was dealt, for Restart.
    pub start: Board,
    pub board: Board,
    pub moves: u32,
    /// The color the Hint button suggests, or None when it wasn't pressed.
    pub hint: Option<u8>,
    pub last: Option<LastMove>,
    /// Whether the board was just filled in fewer moves than ever before.
    pub is_record: bool,
}
