//! Step 1: read the color of a square
//!
//! The board is a Vec of rows from top to bottom, and each row is a Vec of
//! colors from left to right. Colors are numbers: 0 is red, 1 yellow, 2 blue,
//! 3 green, 4 purple and 5 white.
//!
//! ```text
//!            col 0  1  2
//!     row 0      0  0  4        board = vec![vec![0, 0, 4],
//!     row 1      2  0  1                     vec![2, 0, 1],
//!     row 2      3  5  1                     vec![3, 5, 1]]
//! ```
//!
//! So board[1] is the middle row, and board[1][2] is the last square in that
//! row: Cell { col: 2, row: 1 }, which is yellow.
//!
//! Return the color of the square at cell. The game draws every square in the
//! color this function gives it. Right now it says 0 for every square, so the
//! whole board is red.

use flood::model::{Board, Cell};

pub fn color_at(board: &Board, cell: Cell) -> u8 {
    // TODO: replace this line.
    0
}
