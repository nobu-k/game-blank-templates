//! Step 5: is the tower across?
//!
//! You win when every disc is on the right peg, pegs[2]:
//!
//! ```text
//!       |        |        1
//!       |        |       222        [[], [], [3, 2, 1]]
//!       |        |      33333
//! ```
//!
//! Return whether that's so, in a game with size discs.
//!
//! Right now this always says no, so the game never ends.

use towers::model::Pegs;

pub fn is_solved(pegs: &Pegs, size: u32) -> bool {
    // TODO: replace this line.
    false
}
