//! Step 8: is the game over?
//!
//! The game ends when no peg can jump any more. Return true if any peg on the
//! board still has a jump, and false if none has. Right now this always says
//! true, so the game never ends.
//!
//! Go through every cell of the grid, with a loop over the rows and another
//! one over the columns inside it. As soon as jumps_from finds a jump for a
//! cell, return true: no need to look any further. If the loops finish
//! without finding one, return false.
//!
//! You don't have to check for a peg first: for an empty hole or a corner,
//! jumps_from finds nothing.

use crate::step06_jumps_from::jumps_from;
use pegsolitaire::model::{Board, Cell};

pub fn any_jump_left(board: &Board) -> bool {
    // TODO: replace this line.
    true
}
