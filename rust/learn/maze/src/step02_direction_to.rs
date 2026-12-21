//! Step 2: which way is that square?
//!
//! You can also walk by clicking a square, as long as it's right next to you.
//! Then the game needs to know which way to go. Return the direction from
//! `start` to `end`:
//!
//! ```text
//!                    (2, 1)
//!                  Some(Up)
//!     (1, 2)        start        (3, 2)
//!   Some(Left)      (2, 2)    Some(Right)
//!                   (2, 3)
//!                 Some(Down)
//! ```
//!
//! If `end` isn't one of those four squares, return `None`: it's further
//! away, or diagonal, or the same square.
//!
//! `DIRECTIONS` holds the four: `[Up, Right, Down, Left]`. Try each with your
//! `neighbor` from step 1, and see which one gets to `end`. Two Cells are
//! equal, with ==, when both their col and their row are.
//!
//! Right now this always returns None, so clicking does nothing.

use maze::model::{Cell, DIRECTIONS, Direction};

use crate::step01_neighbor::neighbor;

pub fn direction_to(start: Cell, end: Cell) -> Option<Direction> {
    // TODO: replace this line.
    None
}
