//! Step 6: where can this peg go?
//!
//! Return the holes the peg at cell can jump to. A peg only ever lands two
//! holes away, so there are four places to look at, marked x here:
//!
//! ```text
//!         x
//!         o
//!     x o P o x
//!         o
//!         x
//! ```
//!
//! Make a list of those four cells, then keep the ones can_jump allows.
//!
//! Right now this returns an empty Vec, so when you pick a peg, no hole
//! lights up.

use crate::step04_can_jump::can_jump;
use pegsolitaire::model::{Board, Cell};

pub fn jumps_from(board: &Board, cell: Cell) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
