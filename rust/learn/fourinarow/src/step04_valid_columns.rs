//! Step 4: find the columns with room
//!
//! Return a Vec of the columns that aren't full yet, from left to right. A
//! column is full when its top space, in row 0, has a disc. For this board:
//!
//! ```text
//! 0 1 2 3 4 5 6
//! R . . Y . . .
//! Y . . R . . .
//! R . . Y . . .        valid_columns(&board) is vec![1, 2, 4, 5, 6]
//! Y . . R . . .
//! R . . Y . . .
//! Y . R R . . .
//! ```
//!
//! When you play against the computer, it picks one of these columns. Right
//! now the Vec is always empty, so the computer can't find a column.

use fourinarow::model::{Board, COLS};

pub fn valid_columns(board: &Board) -> Vec<usize> {
    // TODO: replace this line.
    Vec::new()
}
