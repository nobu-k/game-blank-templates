//! Step 3: find the free squares
//!
//! Return a Vec of the numbers of the squares that are still empty, from low
//! to high. For this board:
//!
//! ```text
//! X . O         0 1 2
//! . X .         3 4 5        empty_squares(&board) is vec![1, 3, 5, 7, 8]
//! O . .         6 7 8
//! ```
//!
//! When you play against the computer, it picks one of these squares for
//! its O. Right now the Vec is always empty, so the computer can't find a
//! square.

use tictactoe::model::Board;

pub fn empty_squares(board: &Board) -> Vec<usize> {
    // TODO: replace this line.
    Vec::new()
}
