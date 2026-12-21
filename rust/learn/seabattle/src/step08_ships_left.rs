//! Step 8: count the ships afloat
//!
//! Return how many ships of fleet are not sunk yet by shots.
//!
//! Right now this counts every ship, sunk or not, so the counters at the top
//! never go down.

use seabattle::model::{Cell, Ship};

use crate::step07_is_sunk::is_sunk;

pub fn ships_left(fleet: &[Ship], shots: &[Cell]) -> usize {
    // TODO: replace this line.
    fleet.len()
}
