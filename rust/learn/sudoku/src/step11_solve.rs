//! Step 11: solve any puzzle
//!
//! This is the biggest step. Take your time!
//!
//! Return the grid with every empty cell filled in so that nothing clashes, as
//! Some(grid), or None if that can't be done. The Give up button shows what
//! this returns.
//!
//! A computer can't think about a puzzle the way you do, but it can guess
//! very fast. Put a digit that fits in the first empty cell, and solve the
//! rest. If the rest can't be solved, the guess was wrong: try the next digit.
//! That's called backtracking. One way to write it:
//!
//! ```text
//! 1. Find the first empty cell:
//!      grid.iter().position(|&digit| digit == 0)
//!    gives Some(cell), or None if no cell is empty. Then the grid is full:
//!    return Some(*grid), a copy of it.
//! 2. For each digit in candidates(grid, cell):
//!      - put it in: let next = set_value(*grid, cell, digit);
//!      - solve the rest by calling solve(&next)
//!      - if that gives Some(solved), return Some(solved).
//! 3. After the loop, return None: nothing fits in this cell, so a guess
//!    made earlier must be wrong. The call that made it tries its next
//!    digit.
//! ```
//!
//! A function that calls itself is called recursive. Every call fills one more
//! cell, so it never goes deeper than 81 calls. What would happen if it
//! called solve(grid) instead of solve(&next)?

use sudoku::model::Grid;

use crate::step04_set_value::set_value;
use crate::step08_candidates::candidates;

pub fn solve(grid: &Grid) -> Option<Grid> {
    // TODO: replace this line.
    None
}
