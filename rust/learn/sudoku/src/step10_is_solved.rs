//! Step 10: notice a solved puzzle
//!
//! Return true if every cell holds a digit and no digit clashes, and false
//! otherwise.
//!
//! Right now this always returns false, so the game never ends: even when the
//! grid is full and nothing is red, the clock keeps running.

use sudoku::model::Grid;

use crate::step07_conflicts::conflicts;

pub fn is_solved(grid: &Grid) -> bool {
    // TODO: replace this line.
    false
}
