//! Step 1: read a square
//!
//! A nonogram is a grid of squares. You fill some of them in, and if you fill
//! the right ones, a picture appears. The game keeps your marks in `grid`, a
//! Vec of rows from top to bottom. Each row is a Vec of marks from left to
//! right, and each mark is one of three:
//!
//! ```text
//! Mark::Empty     nothing there yet
//! Mark::Filled    a filled square
//! Mark::Crossed   crossed out: you're sure it stays empty
//!
//!               col 0          col 1          col 2
//! row 0    vec![Mark::Filled,  Mark::Empty,   Mark::Crossed],
//! row 1    vec![Mark::Empty,   Mark::Filled,  Mark::Filled ],
//! row 2    vec![Mark::Empty,   Mark::Empty,   Mark::Filled ],
//! ```
//!
//! So grid[1] is row 1, and grid[1][2] is the mark in row 1, column 2: here
//! it's Mark::Filled.
//!
//! Return the mark at `cell`. Its row is cell.row and its column cell.col.
//!
//! The board also asks about squares just past the edge of the grid, to see
//! whether a filled square has filled neighbors to join up with. There is no
//! square there, so return Mark::Empty. Careful: grid[5] stops the program
//! with "index out of bounds", but grid.get(5) gives None instead. And
//! cell.row and cell.col are i32s, which can be -1, while a Vec index is a
//! usize, which can't. So deal with negative numbers first, then turn them
//! into a usize with `as usize`.
//!
//! Right now this always returns Mark::Empty, so the game draws every square
//! as empty, whatever you click.

use nonogram::model::{Cell, Grid, Mark};

pub fn cell_at(grid: &Grid, cell: Cell) -> Mark {
    // TODO: replace this line.
    Mark::Empty
}
