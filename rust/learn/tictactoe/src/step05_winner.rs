//! Step 5: find the winner
//!
//! There are eight ways to get three in a row. They're all in the array
//! `LINES`, which is already imported below:
//!
//! ```text
//! [0, 1, 2], [3, 4, 5], [6, 7, 8],     the rows
//! [0, 3, 6], [1, 4, 7], [2, 5, 8],     the columns
//! [0, 4, 8], [2, 4, 6],                the diagonals
//! ```
//!
//! Return the mark that has three in a row on any of them: Some(Mark::X) or
//! Some(Mark::O). If nobody has, return None.
//!
//! Right now there's never a winner, so the game goes on after three in a
//! row.

use tictactoe::model::{Board, LINES, Mark};

use crate::step04_three_in_a_row::three_in_a_row;

pub fn winner(board: &Board) -> Option<Mark> {
    // TODO: replace this line.
    None
}
