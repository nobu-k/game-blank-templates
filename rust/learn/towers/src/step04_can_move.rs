//! Step 4: may it go there?
//!
//! The one rule of the game: a disc may only go on an empty peg, or on a
//! larger disc.
//!
//! ```text
//!      222       |        |
//!     33333      |        1        [[3, 2], [], [1]]
//! ```
//!
//! Here disc 2 may go on the middle peg, which is empty, but not on the
//! right one, where disc 1 is smaller. Disc 1 may go on either other peg.
//!
//! Return whether the top disc of peg number from may go on peg number to.
//! The pegs are numbered 0, 1 and 2 from the left, so the top disc of peg
//! from is top_disc(&pegs[from]). Remember that top_disc gives 0 for an
//! empty peg.
//!
//!   - If peg from is empty, there's nothing to move: return false.
//!   - If peg to is empty, the disc may go there.
//!   - Otherwise, it may go there if it's smaller than the top disc of to.
//!
//! When you lift a disc, the game asks this about the other two pegs, and
//! shows an arrow where it may go and a cross where it may not. It won't let
//! a disc go where it may not. Right now this always says yes, so any disc
//! can go anywhere, even on a smaller one.

use crate::step02_top_disc::top_disc;
use towers::model::Pegs;

pub fn can_move(pegs: &Pegs, from: usize, to: usize) -> bool {
    // TODO: replace this line.
    true
}
