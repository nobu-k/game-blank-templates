//! Step 1: find the row of a cell
//!
//! The grid has 81 cells, and the game numbers them row by row, starting with
//! 0 in the top left corner:
//!
//! ```text
//!              col 0  1  2   3  4  5   6  7  8
//!
//!     row 0        0  1  2   3  4  5   6  7  8
//!     row 1        9 10 11  12 13 14  15 16 17
//!     row 2       18 19 20  21 22 23  24 25 26
//!     row 3       27 28 29  30 31 32  33 34 35
//!     ...
//!     row 8       72 73 74  75 76 77  78 79 80
//! ```
//!
//! A Grid is an array of 81 digits in this order, with 0 for an empty cell. So
//! the digit in cell 13 is grid[13].
//!
//! Return the row that `cell` is in: 0 for the top row, down to 8 for the
//! bottom one. Each row has 9 cells, so cells 0 to 8 are in row 0, cells 9 to
//! 17 in row 1, and so on.
//!
//! Right now this returns 9, which is no row at all, so when you click a cell,
//! only that cell lights up.

pub fn row_of(cell: usize) -> usize {
    // TODO: replace this line.
    9
}
