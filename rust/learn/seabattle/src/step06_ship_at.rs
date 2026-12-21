//! Step 6: hit something
//!
//! Return the ship of fleet that covers cell, as Some(ship), or None if that
//! square is open water. Your ship_cells and has_cell can tell whether a ship
//! covers it.
//!
//! Right now there is never a ship anywhere, so every shot is a miss: yours,
//! and the computer's too.

use seabattle::model::{Cell, Ship};

use crate::step01_ship_cells::ship_cells;
use crate::step05_has_cell::has_cell;

pub fn ship_at(fleet: &[Ship], cell: Cell) -> Option<Ship> {
    // TODO: replace this line.
    None
}
