//! Step 7: sink a ship
//!
//! A ship sinks once every one of its squares has been hit. shots lists the
//! squares fired at so far, in any order, misses too. Return true if every
//! square of ship is in it, and false if not.
//!
//! Right now ships never sink, however often you hit them.

use seabattle::model::{Cell, Ship};

use crate::step01_ship_cells::ship_cells;
use crate::step05_has_cell::has_cell;

pub fn is_sunk(ship: Ship, shots: &[Cell]) -> bool {
    // TODO: replace this line.
    false
}
