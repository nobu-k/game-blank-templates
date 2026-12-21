//! Step 1: the shape of the board
//!
//! The board is a cross of 33 holes on a grid of 7 × 7 squares. The squares in
//! the four corners have no holes:
//!
//! ```text
//!              col 0 1 2 3 4 5 6
//!           row 0      o o o
//!           row 1      o o o
//!           row 2  o o o o o o o
//!           row 3  o o o o o o o
//!           row 4  o o o o o o o
//!           row 5      o o o
//!           row 6      o o o
//! ```
//!
//! A cell is a column and a row, such as Cell { col: 3, row: 0 }, the middle of
//! the top row. Return whether a cell is one of the holes (o).
//!
//! Right now this only checks that the cell is inside the grid (SIZE is 7), so
//! the board is a square of 49 holes. Leave out the corners: a cell is on the
//! board when it is inside the grid, and also in one of the middle three
//! columns (2, 3 or 4) or in one of the middle three rows.

use pegsolitaire::model::{Cell, SIZE};

pub fn is_on_board(cell: Cell) -> bool {
    let Cell { col, row } = cell;
    let is_in_square = col >= 0 && col < SIZE && row >= 0 && row < SIZE;
    // TODO: leave out the four corners.
    is_in_square
}
