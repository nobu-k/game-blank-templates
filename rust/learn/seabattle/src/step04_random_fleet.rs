//! Step 4: hide a fleet at random
//!
//! Right now every fleet is the same: five ships stacked in the top left
//! corner. The computer hides its fleet there in every game, and the Random
//! button gives you that one too.
//!
//! Return a new fleet with a ship for each length in FLEET (5, 4, 3, 3 and 2),
//! in that order. Put each ship at a random place where it fits on the grid
//! and doesn't touch the ships before it.
//!
//! One way to do it:
//!
//! ```text
//! 1. Make an empty Vec for the fleet: let mut fleet = Vec::new();
//! 2. For each length in FLEET:
//!      a. Make an empty Vec for the places it could go: let mut options = Vec::new();
//!      b. Loop over every row and every column, both in 0..SIZE, and over
//!         both DIRECTIONS, Across and Down. For each, make the ship
//!         Ship { start: Cell { col, row }, length, direction } and get its
//!         squares. If they fit on the grid and don't touch &fleet, push the
//!         ship onto options.
//!      c. Pick one of the options at random, and push it onto fleet.
//! 3. Return fleet.
//! ```
//!
//! Get random numbers by calling random(). Each call gives an f64 from 0 up
//! to, but not including, 1. Use it and nothing else, so the checks can give
//! it the numbers they want.
//!
//! Why not put a ship anywhere and try again when it doesn't fit? That could
//! take many tries. A ship picked from the options always fits.

use seabattle::model::{Cell, DIRECTIONS, Direction, FLEET, SIZE, Ship};

use crate::step01_ship_cells::ship_cells;
use crate::step02_fits_on_grid::fits_on_grid;
use crate::step03_touches_fleet::touches_fleet;

pub fn random_fleet(random: &mut dyn FnMut() -> f64) -> Vec<Ship> {
    // TODO: replace all of this.
    let mut fleet = Vec::new();
    for (index, length) in FLEET.into_iter().enumerate() {
        fleet.push(Ship { start: Cell { col: 0, row: index as i32 * 2 }, length, direction: Direction::Across });
    }
    fleet
}
