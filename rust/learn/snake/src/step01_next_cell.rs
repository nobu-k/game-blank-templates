//! Step 1: find the next cell
//!
//! The board has 20 columns and 15 rows. Column 0 is on the left, and row 0 is
//! at the top, so rows count down the screen like lines of text. These are the
//! cells around `Cell { col: 5, row: 7 }`, as (col, row):
//!
//! ```text
//!                  (5, 6)
//!                    Up
//!     (4, 7) Left    *    Right (6, 7)
//!                   Down
//!                  (5, 8)
//! ```
//!
//! Return the cell next to `cell` in `direction`, which is `Direction::Up`,
//! `Direction::Down`, `Direction::Left` or `Direction::Right`. Don't worry
//! about the walls: a cell off the board is fine for now.
//!
//! Right now this returns the cell it gets, so the snake stays where it is.
//! A `match` on the direction picks one of four new cells.

use snake::model::{Cell, Direction};

pub fn next_cell(cell: Cell, direction: Direction) -> Cell {
    // TODO: replace this line.
    cell
}
