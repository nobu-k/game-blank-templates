//! Step 1: find the empty squares
//!
//! The board is a Vec of four rows, from top to bottom. Each row is a Vec of
//! four numbers, from left to right. A 0 is an empty square:
//!
//! ```text
//! vec![                      . 2 . .
//!     vec![0, 2, 0, 0],      . . . .
//!     vec![0, 0, 0, 0],      4 . . 2
//!     vec![4, 0, 0, 2],      . . . .
//!     vec![0, 0, 0, 0],
//! ]
//! ```
//!
//! Rows and columns count from 0, so board[2][0] is the 4: row 2, column 0.
//!
//! Return a Vec of every empty square as a Cell { row, col }. Go row by row
//! from the top, and from left to right in each row, the way you read a
//! page. For the board above, the Vec starts like this:
//!
//! ```text
//! [Cell { row: 0, col: 0 }, Cell { row: 0, col: 2 }, Cell { row: 0, col: 3 }, Cell { row: 1, col: 0 }, ...]
//! ```
//!
//! New tiles only go on empty squares. Right now this finds none, so the
//! board stays empty.

use doubles::model::{Board, Cell};

pub fn empty_cells(board: &Board) -> Vec<Cell> {
    let mut cells = Vec::new();
    // TODO: push every empty square onto cells.
    cells
}
