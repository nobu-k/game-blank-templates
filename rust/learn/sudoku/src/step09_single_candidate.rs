//! Step 9: find a sure thing for the Hint button
//!
//! When only one digit fits in an empty cell, that digit has to go there.
//! Return the first such cell, counting from 0, together with its digit, as
//! Some(Single { cell: 2, digit: 6 }) for example. If no empty cell has exactly
//! one candidate, return None.
//!
//! Watch out: a cell that already holds a digit often has just one candidate
//! too, its own digit. Skip those.
//!
//! Right now this returns None, so Hint never finds anything.

use sudoku::model::{Grid, Single};

use crate::step08_candidates::candidates;

pub fn single_candidate(grid: &Grid) -> Option<Single> {
    // TODO: replace this line.
    None
}
