//! Step 8: chase the lights down
//!
//! Lights Out has a trick, called chasing the lights. Go through the rows from
//! the top. For every light that is on, press the light right below it: that
//! switches it off. Row by row, the lights move down, until only the bottom
//! row is lit, or none at all:
//!
//! ```text
//! # . .        . . .        . . .
//! . . .  --->  # # .  --->  . . .
//! . . .        # . .        # . #
//! ```
//!
//! Here that's a press below the top light, then one below each of the two
//! lights it turned on in the middle row.
//!
//! Return a Vec of the cells that one such pass presses. The Hint button marks
//! them. Right now this returns an empty Vec, so the hint finds nothing.
//!
//! This is the hardest step. One way to do it:
//!
//! ```text
//! 1. Make an empty Vec for the presses, and a copy of the board to press
//!    on: let mut next = board.clone();
//! 2. Loop over the rows from the top, leaving out the bottom row: it has no
//!    row below it.
//! 3. Inside that, loop over the columns. If the light at that column and
//!    row is on in next:
//!      - push the cell below it, one row further down, onto your Vec,
//!      - press it: next = press(next, below);
//! 4. Return the Vec.
//! ```
//!
//! Why look at next and not at board? Each press also switches lights in the
//! row below, and that's the row you look at next.
//!
//! Once only the bottom row is lit, a pass finds nothing to press. Then the
//! game tries every way to press lights in the top row, chases each with your
//! function, and marks the one that switches every light off.

use lightsout::model::{Board, Cell};

use crate::step01_is_lit::is_lit;
use crate::step04_press::press;

pub fn chase_hint(board: &Board) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
