//! Step 1: stack the tower
//!
//! The game has three pegs, and a tower of discs on the left one. Each disc
//! is a number, its size: 1 is the smallest. Each peg is a Vec of the discs
//! on it, from the bottom up. And the pegs are a Vec of the three pegs, from
//! left to right. So this is how a game with 3 discs starts:
//!
//! ```text
//!       1        |        |
//!      222       |        |
//!     33333      |        |
//!   ---------------------------
//!
//!   vec![vec![3, 2, 1], vec![], vec![]]
//! ```
//!
//! Return the pegs at the start of a game with size discs: all of them on
//! the left peg, the largest at the bottom, and the other two pegs empty.
//!
//! Right now there's only one disc, the smallest, however many you pick
//! under the board.

use towers::model::Pegs;

pub fn start_pegs(size: u32) -> Pegs {
    // TODO: replace this line.
    vec![vec![1], vec![], vec![]]
}
