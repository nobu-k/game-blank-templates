//! Step 2: take a step
//!
//! A direction says where one step across the board goes: how many columns
//! to the right, and how many rows down. Negative numbers go left and up.
//!
//! ```text
//! Direction { col: 1, row: 0 }       one square to the right
//! Direction { col: 0, row: -1 }      one square up
//! Direction { col: -1, row: 1 }      diagonally, down and to the left
//! ```
//!
//! Return the cell one step away from `cell` in `direction`. For example,
//!
//! ```text
//! next_cell(Cell { col: 3, row: 4 }, Direction { col: -1, row: 1 })
//! ```
//!
//! is Cell { col: 2, row: 5 }. If the step leads off the board, return that
//! cell anyway: the code that asks will notice.
//!
//! The arrow keys move a cursor over the board with this. Right now it
//! returns `cell` as it is, so the cursor doesn't move.

use reversi::model::{Cell, Direction};

pub fn next_cell(cell: Cell, direction: Direction) -> Cell {
    // TODO: replace this line.
    cell
}
