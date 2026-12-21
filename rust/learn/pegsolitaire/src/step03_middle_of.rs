//! Step 3: the hole in between
//!
//! A peg jumps over its neighbor into the empty hole right behind it, and the
//! neighbor comes off the board:
//!
//! ```text
//! from  over  to              from  over  to
//!  o     o     .     --->      .     .     o
//! ```
//!
//! Return the cell halfway between from and to: that's where the peg that
//! gets jumped over is. For example, halfway between Cell { col: 3, row: 1 }
//! and Cell { col: 3, row: 3 } is Cell { col: 3, row: 2 }.
//!
//! Right now this returns to, so the game can't tell which peg a jump would
//! take.

use pegsolitaire::model::Cell;

pub fn middle_of(from: Cell, to: Cell) -> Cell {
    // TODO: replace this line.
    to
}
