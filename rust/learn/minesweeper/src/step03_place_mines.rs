//! Step 3: hide the mines
//!
//! The mines go down when you reveal your first square, so the game can keep
//! that one safe. Return a Vec of count different cells for the mines, on a
//! board of size × size squares, picked at random. None of them may be on
//! safe_cell or next to it, so the first square always opens an area to start
//! from.
//!
//! Think of drawing names from a hat:
//!
//! ```text
//! 1. Make a Vec, free, of every cell that may get a mine: go through every
//!    row and column, and leave out the cells on or next to safe_cell. A cell
//!    is next to it when its column and its row are both at most 1 away, as
//!    in col.abs_diff(safe_cell.col) <= 1.
//! 2. Make an empty Vec, mines.
//! 3. While mines has fewer than count cells: pick a random cell from free,
//!    push it onto mines and take it out of free, so it can't be picked again.
//! 4. Return mines.
//! ```
//!
//! Get random numbers by calling random(). Each call gives an f64 from 0 up
//! to, but not including, 1. Use it and nothing else, so the checks can give
//! it the numbers they want.
//!
//! Right now there are no mines at all.

use minesweeper::model::Cell;

pub fn place_mines(size: usize, count: usize, safe_cell: Cell, random: &mut dyn FnMut() -> f64) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
