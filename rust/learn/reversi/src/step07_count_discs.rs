//! Step 7: count the discs
//!
//! Return how many discs each player has on the board, as a DiscCounts with
//! a number for each. At the start, that's:
//!
//! ```text
//! DiscCounts { yellow: 2, purple: 2 }
//! ```
//!
//! Look at every square of every row. Empty squares hold None: skip them.
//!
//! The numbers at the top of the window show this, and at the end it decides
//! who wins. Right now both are always 0.

use reversi::model::{Board, DiscCounts, Player};

pub fn count_discs(board: &Board) -> DiscCounts {
    // TODO: replace this line.
    DiscCounts { yellow: 0, purple: 0 }
}
