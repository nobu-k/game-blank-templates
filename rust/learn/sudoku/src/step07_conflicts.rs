//! Step 7: spot the digits that clash
//!
//! Return the numbers of all the cells whose digit is also in one of their
//! peers, in any order. The game shows those digits in red, with a red corner.
//!
//! ```text
//!     . 5 . | . . 2 | . 5 .
//!     . . . | . . . | . . .      The two 5s in the top row clash,
//!     . . 9 | . . . | . . .      so here the Vec is vec![1, 7].
//!     ...
//! ```
//!
//! Empty cells (0) never clash, even though their peers have plenty of 0s.
//!
//! Right now this returns an empty Vec, so nothing turns red.

use sudoku::model::Grid;

use crate::step06_peers::peers;

pub fn conflicts(grid: &Grid) -> Vec<usize> {
    // TODO: replace this line.
    Vec::new()
}
