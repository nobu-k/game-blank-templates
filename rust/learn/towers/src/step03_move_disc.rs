//! Step 3: move a disc
//!
//! Return the pegs after the top disc of peg from has moved on top of peg
//! to. (Rust keeps the word move for itself, so this is move_disc.) For
//! instance, move_disc(pegs, 0, 1) does this:
//!
//! ```text
//!      222       |        |                    |        |        |
//!     33333      |        1         --->     33333     222       1
//!
//!     [[3, 2], [], [1]]             --->     [[3], [2], [1]]
//! ```
//!
//! Don't worry yet about whether the move is allowed: that's the next step.
//!
//! move_disc gets Pegs, not &Pegs: the pegs are its own, to change and hand
//! back. The game gives it a copy and keeps its own pegs.
//!
//! Right now this returns the pegs as they are, so a disc you drop on
//! another peg falls back on its own.

use crate::step02_top_disc::top_disc;
use towers::model::Pegs;

pub fn move_disc(pegs: Pegs, from: usize, to: usize) -> Pegs {
    // TODO: move the top disc of pegs[from] onto pegs[to].
    pegs
}
