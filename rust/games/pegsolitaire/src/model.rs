//! The shapes of Peg Solitaire's data, and the numbers that define the game.

/// The board is drawn on a square grid of this many columns and rows.
pub const SIZE: i32 = 7;

/// A position on the board. Column 0 is on the left, row 0 at the top.
/// They can be negative or too big: then the cell is off the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// Rows from top to bottom, each a Vec of holes from left to right: true for
/// a hole with a peg in it. So a hole is found at board[row][col]. The corners
/// of the grid are not part of the board, and are always false.
pub type Board = Vec<Vec<bool>>;

/// The hole in the middle of the board: empty at the start, best at the end.
pub const CENTER: Cell = Cell { col: 3, row: 3 };

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    /// Every board of this game, oldest first. The last one is in play.
    pub history: Vec<Board>,
    /// The peg picked to jump with, or None when none is.
    pub picked: Option<Cell>,
    /// The fewest pegs ever left at the end of a game. None until one ends.
    pub best: Option<usize>,
    /// Whether this game just ended with fewer pegs left than ever before.
    pub is_record: bool,
}
