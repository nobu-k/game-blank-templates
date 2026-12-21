//! Step 5: add up the points
//!
//! This moves the whole board to the left: every row slides, then merges.
//! Each call to merge_row gives points too, but this throws them away, so
//! Score stays at 0.
//!
//! Add up the points of all the rows, and return them with the new board,
//! as a Moved { board, points }:
//!
//! ```text
//! 2 2 . .             4 . . .
//! 4 . 4 .    --->     8 . . .     points: 4 + 8 = 12
//! . . . 2             2 . . .
//! 8 4 2 .             8 4 2 .
//! ```
//!
//! You'll need a for loop over the rows instead of map and collect, so that
//! you can keep the points of each row as you go.

use doubles::model::{Board, Moved};

use crate::step03_slide_row::slide_row;
use crate::step04_merge_row::merge_row;

pub fn move_left(board: &Board) -> Moved {
    // TODO: add up the points.
    Moved { board: board.iter().map(|row| merge_row(&slide_row(row)).row).collect(), points: 0 }
}
