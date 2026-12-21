//! Step 8: don't bite yourself
//!
//! Return `true` if the head, `snake[0]`, is on the same cell as any other
//! part of the snake. That happens when the head moves onto its own body, and
//! it ends the game.
//!
//! Don't compare the head with itself: it's always on its own cell!
//!
//! Right now the snake slides right through itself.

use snake::model::Cell;

use crate::step05_same_cell::same_cell;

pub fn hits_itself(snake: &[Cell]) -> bool {
    // TODO: replace this line.
    false
}
