//! Step 4: flip a line
//!
//! This is the heart of Reversi, and the biggest step. Take your time!
//!
//! A new disc flips the other player's discs when it traps a line of them:
//! the line has to end in one of your own discs, with no gap. Here are four
//! rows, where yellow puts a disc on + and looks to the right, in the
//! direction Direction { col: 1, row: 0 }:
//!
//! ```text
//! . + P P P Y . .      The three P's flip: the line ends in a Y.
//! . + P P P . . .      Nothing flips: there's a gap after the P's.
//! . . . . . + P P      Nothing flips: the P's run off the board.
//! . + Y P Y . . .      Nothing flips: the first disc is yellow's own.
//! ```
//!
//! Return the cells of the discs that `player` would flip by putting a disc
//! on `cell`, looking only in `direction`. If nothing flips, return an
//! empty Vec.
//!
//! Walk away from `cell`, one step at a time:
//!
//! 1. Make an empty Vec for the discs you walk past.
//! 2. Take a step with next_cell, and look at the square with piece_at.
//! 3. If it's empty, or off the board, there's a gap: return Vec::new().
//! 4. If it's `player`'s own disc, the line is trapped: return your Vec.
//! 5. Otherwise it's the other player's disc. Push its cell onto your Vec,
//!    and go back to point 2.
//!
//! The board is 8 squares wide, so you never need more than 7 steps. A loop
//! that runs 7 times at most, for _ in 1..8, makes sure the walk always ends.
//!
//! The game asks this function about lines to the right of every new disc.
//! Right now it never finds any, so nothing flips.

use reversi::model::{Board, Cell, Direction, Player};

use crate::step01_piece_at::piece_at;
use crate::step02_next_cell::next_cell;

pub fn flips_in_direction(board: &Board, cell: Cell, direction: Direction, player: Player) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
