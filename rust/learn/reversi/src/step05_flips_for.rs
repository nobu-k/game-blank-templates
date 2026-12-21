//! Step 5: look all around
//!
//! A new disc can trap lines in all eight directions at once. A yellow disc
//! on + here flips all eight P's around it:
//!
//! ```text
//! Y . Y . Y
//! . P P P .
//! Y P + P Y
//! . P P P .
//! Y . Y . Y
//! ```
//!
//! The eight directions are in the array DIRECTIONS, imported below. Return
//! the discs that flips_in_direction finds in each of them, all together in
//! one Vec.
//!
//! Right now this looks only to the right, so only lines to the right of a
//! new disc flip.

use reversi::model::{Board, Cell, DIRECTIONS, Direction, Player};

use crate::step04_flips_in_direction::flips_in_direction;

pub fn flips_for(board: &Board, cell: Cell, player: Player) -> Vec<Cell> {
    // TODO: look in all eight directions, not only to the right.
    flips_in_direction(board, cell, Direction { col: 1, row: 0 }, player)
}
