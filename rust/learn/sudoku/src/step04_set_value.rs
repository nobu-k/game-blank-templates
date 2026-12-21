//! Step 4: write a digit into a cell
//!
//! Return the grid with `value` in `cell`, and every other cell the same as
//! before. A `value` of 0 empties the cell.
//!
//! A Grid is an array, [u8; 81], and arrays of numbers are Copy: the game hands
//! you a copy of its grid, so you can change yours without changing the game's.
//! The solver in step 11 counts on that: it tries out digits on copies, and
//! goes back to the grid it had before when a guess doesn't work out. To change
//! your copy, you have to say so first:
//!
//! ```text
//! let mut grid = grid;
//! ```
//!
//! You don't have to protect the digits the puzzle came with: the game makes
//! sure that nobody types over those.
//!
//! Right now this returns the grid as it was, so typing a digit does nothing.

use sudoku::model::Grid;

pub fn set_value(grid: Grid, cell: usize, value: u8) -> Grid {
    // TODO: replace this line.
    grid
}
