//! Step 4: spot three in a row
//!
//! A line is an array of three square numbers, such as [0, 1, 2] for the top
//! row or [2, 4, 6] for a diagonal:
//!
//! ```text
//!  0 | 1 | 2
//! ---+---+---
//!  3 | 4 | 5
//! ---+---+---
//!  6 | 7 | 8
//! ```
//!
//! Return true if all three squares of `line` hold the same mark, and false
//! if not. Watch out: three empty squares are the same too (None, None and
//! None), but they aren't three in a row.
//!
//! Right now this is always false, so nothing lights up.

use tictactoe::model::{Board, Line};

pub fn three_in_a_row(board: &Board, line: Line) -> bool {
    // TODO: replace this line.
    false
}
