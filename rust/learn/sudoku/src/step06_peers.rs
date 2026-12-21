//! Step 6: find the peers of a cell
//!
//! A digit may be only once in each row, each column and each box. So the
//! cells that matter to a cell are the others in its row, its column and its
//! box. Sudoku players call them its peers. Every cell has 20 of them:
//!
//! ```text
//!     . . . | . . . | # . .
//!     . . . | . . . | # . .
//!     . . . | . . . | # . .      The peers of cell 33 (O):
//!     ------+-------+------
//!     # # # | # # # | O # #      8 in its row,
//!     . . . | . . . | # # #      8 in its column,
//!     . . . | . . . | # # #      and the 4 others in its box.
//!     ------+-------+------
//!     . . . | . . . | # . .
//!     . . . | . . . | # . .
//!     . . . | . . . | # . .
//! ```
//!
//! Return the numbers of the peers of `cell`, in any order, each of them
//! once. Leave out `cell` itself.
//!
//! Right now this returns an empty Vec. The game uses peers to keep your
//! pencil marks tidy: once it works, writing a digit in a cell rubs out the
//! pencil marks of that digit in its row, column and box.

use crate::step01_row_of::row_of;
use crate::step02_col_of::col_of;
use crate::step03_box_of::box_of;

pub fn peers(cell: usize) -> Vec<usize> {
    // TODO: replace this line.
    Vec::new()
}
