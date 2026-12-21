//! Step 3: find the box of a cell
//!
//! The thick lines cut the grid into nine boxes of 3 × 3 cells. They're
//! numbered like the cells, row by row. This is the number of the box that
//! each cell is in:
//!
//! ```text
//!     0 0 0 | 1 1 1 | 2 2 2
//!     0 0 0 | 1 1 1 | 2 2 2
//!     0 0 0 | 1 1 1 | 2 2 2
//!     ------+-------+------
//!     3 3 3 | 4 4 4 | 5 5 5
//!     3 3 3 | 4 4 4 | 5 5 5
//!     3 3 3 | 4 4 4 | 5 5 5
//!     ------+-------+------
//!     6 6 6 | 7 7 7 | 8 8 8
//!     6 6 6 | 7 7 7 | 8 8 8
//!     6 6 6 | 7 7 7 | 8 8 8
//! ```
//!
//! Return the number of the box that `cell` is in. One way to do it:
//!
//! ```text
//! 1. Get the cell's row and column with your row_of and col_of.
//! 2. Divide the row by 3. That gives 0 for the top three rows, 1 for the
//!    middle three and 2 for the bottom three: the band of boxes that the
//!    cell is in.
//! 3. Do the same with the column, to find out which box of the band it is.
//! 4. Each band has 3 boxes, so the box number is the band times 3, plus
//!    the box of the band.
//! ```
//!
//! Right now this returns 9, so a cell's box doesn't light up yet.

use crate::step01_row_of::row_of;
use crate::step02_col_of::col_of;

pub fn box_of(cell: usize) -> usize {
    // TODO: replace this line.
    9
}
