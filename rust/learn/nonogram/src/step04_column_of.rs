//! Step 4: take one column
//!
//! The numbers above each column work the same way. But the grid is a Vec of
//! rows, so a column isn't in there as one Vec. It's one mark from each row:
//!
//! ```text
//! grid         column_of(&grid, 1)
//!
//! # . x              .
//! . # #              #
//! . . #              .
//! ```
//!
//! (In drawings like these, # is Mark::Filled, x is Mark::Crossed and . is
//! Mark::Empty.)
//!
//! Return the marks of column number `col` as a Vec, from the top row to the
//! bottom one: here, vec![Mark::Empty, Mark::Filled, Mark::Empty]. Column 0 is
//! on the left. A Mark is Copy, so line[col] gives you a copy of the mark to
//! keep.
//!
//! Right now this returns an empty Vec, so every column's clue says 0.

use nonogram::model::{Grid, Line};

pub fn column_of(grid: &Grid, col: usize) -> Line {
    // TODO: replace this line.
    Vec::new()
}
