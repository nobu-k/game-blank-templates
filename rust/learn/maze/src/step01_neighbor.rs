//! Step 1: find the square next door
//!
//! The maze is a grid of squares. Column 0 is on the left, and row 0 is at the
//! top, so rows count down the screen like lines of text. These are the
//! squares around `Cell { col: 3, row: 2 }`, as (col, row):
//!
//! ```text
//!                  (3, 1)
//!                    Up
//!     (2, 2) Left    *    Right (4, 2)
//!                   Down
//!                  (3, 3)
//! ```
//!
//! Return the square next to `cell` in `direction`, which is `Direction::Up`,
//! `Direction::Right`, `Direction::Down` or `Direction::Left`. Don't worry
//! about walls or the edges yet: a square outside the maze is fine for now.
//!
//! A Cell has two numbers, `cell.col` and `cell.row`, and
//! `Cell { col: 4, row: 2 }` makes a new one. `match direction { ... }` with
//! one arm for each direction picks what to do.
//!
//! Right now this returns the square it gets, so the arrow keys don't move you
//! at all.

use maze::model::{Cell, Direction};

pub fn neighbor(cell: Cell, direction: Direction) -> Cell {
    // TODO: replace this line.
    cell
}
