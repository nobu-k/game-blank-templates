//! Step 1: put a mark on the board
//!
//! The board is an array of nine squares, row by row from the top left. A
//! square holds Some(Mark::X), Some(Mark::O), or None while it's empty. Its
//! number is its place in the array:
//!
//! ```text
//!  0 | 1 | 2
//! ---+---+---        board = [Some(X), None,    None,
//!  3 | 4 | 5                  None,    Some(O), None,
//! ---+---+---                 None,    None,    None]
//!  6 | 7 | 8
//! ```
//!
//! (X is short for Mark::X here, and O for Mark::O.) So board[4] is the
//! center square, and on this board it holds Some(Mark::O).
//!
//! Return the board with `mark` on square number `square`. But if that
//! square already has a mark, return the board as it is: nobody may take a
//! square that's taken.
//!
//! This function gets the board itself, not a reference (&) to it. A board
//! is nine small values, so Rust hands the function a copy: it may change
//! that copy and give it back, and the board it came from stays as it was.
//!
//! Right now this returns the board as it is, so clicking a square does
//! nothing.

use tictactoe::model::{Board, Mark};

pub fn place_mark(board: Board, square: usize, mark: Mark) -> Board {
    // TODO: replace this line.
    board
}
