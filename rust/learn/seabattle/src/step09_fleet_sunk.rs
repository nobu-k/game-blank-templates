//! Step 9: win the battle
//!
//! Return true if every ship of fleet is sunk by shots, and false if any ship
//! is still afloat.
//!
//! Right now this always says false, so the battle never ends. Even with the
//! whole enemy fleet at the bottom of the sea, you can keep on firing.

use seabattle::model::{Cell, Ship};

use crate::step07_is_sunk::is_sunk;
use crate::step08_ships_left::ships_left;

pub fn fleet_sunk(fleet: &[Ship], shots: &[Cell]) -> bool {
    // TODO: replace this line.
    false
}
