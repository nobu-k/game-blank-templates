//! Step 2: stay on the grid
//!
//! The grid has SIZE columns and SIZE rows, and SIZE is 10. They are
//! numbered from 0, so the last column and the last row are number 9:
//!
//! ```text
//!       0 1 2 3 4 5 6 7 8 9
//!     0 . . . . . . . . . .
//!     1 . . . . . . . . . .
//!     …
//!     9 . . . . . . . . . .
//! ```
//!
//! Return true if every one of cells is on the grid, and false if even one
//! of them is off it: with a column or row below 0, or of 10 or more.
//!
//! Right now this always says true, so you can place a ship that sticks out
//! over the edge. Only the part on the grid shows.

use seabattle::model::{Cell, SIZE};

pub fn fits_on_grid(cells: &[Cell]) -> bool {
    // TODO: replace this line.
    true
}
