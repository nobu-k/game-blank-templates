//! Step 6: find the winner
//!
//! Look for four in a row anywhere on the board. Every line of four starts
//! at some cell and runs in one of four directions. They're in the array
//! DIRECTIONS, which is already imported below:
//!
//! ```text
//! Cell { col: 1, row: 0 }      across, to the right
//! Cell { col: 0, row: 1 }      down
//! Cell { col: 1, row: 1 }      diagonally down to the right
//! Cell { col: 1, row: -1 }     diagonally up to the right
//! ```
//!
//! The other four directions find the same lines, from their other end.
//!
//! Go through every cell, row by row. An empty cell starts no line, so skip
//! it. For a cell with a disc, try every direction. As soon as line_of_four
//! finds four cells, return who has them and where, like this:
//!
//! ```text
//! Some(Win { disc: Disc::Red, cells: the four cells })
//! ```
//!
//! If nobody has four in a row, return None. ROWS is 6 and COLS is 7.
//!
//! Right now there's never a winner, so the game goes on after four in a
//! row.

use fourinarow::model::{Board, COLS, Cell, DIRECTIONS, ROWS, Win};

use crate::step05_line_of_four::line_of_four;

pub fn winner(board: &Board) -> Option<Win> {
    // TODO: replace this line.
    None
}
