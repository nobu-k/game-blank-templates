//! Step 1: find your pits
//!
//! The board is an array of 14 numbers: how many stones lie in each pit and
//! store. These are their places in the array:
//!
//! ```text
//!         12  11  10   9   8   7      purple's pits
//!     13                           6
//!          0   1   2   3   4   5      green's pits
//! ```
//!
//! Return the numbers of `player`'s six pits, in a Vec: 0 to 5 for
//! Player::Green, and 7 to 12 for Player::Purple. The stores, 6 and 13, are
//! not pits.
//!
//! Right now this returns an empty Vec, so nobody has a pit: you can't pick
//! one, and neither can the computer.

use mancala::model::Player;

pub fn pits_of(player: Player) -> Vec<usize> {
    // TODO: replace this line.
    Vec::new()
}
