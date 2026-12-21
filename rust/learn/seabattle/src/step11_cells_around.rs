//! Step 11: hunt around a hit
//!
//! Return the squares left of, right of, above and below cell that are on
//! the grid: four in the middle, three along an edge and two in a corner. For
//! the square marked x, they are the ones marked ?:
//!
//! ```text
//!        . ? .
//!        ? x ?
//!        . ? .
//! ```
//!
//! On Hard, once the computer hits one of your ships, it fires at the squares
//! around the hit until the ship sinks. Right now there are no squares around
//! anything, so it carries on at random.

use seabattle::model::Cell;

use crate::step02_fits_on_grid::fits_on_grid;

pub fn cells_around(cell: Cell) -> Vec<Cell> {
    let Cell { col, row } = cell;
    // TODO: replace this line.
    Vec::new()
}
