//! Step 8: solve it!
//!
//! This is the brain behind the Watch button, and the biggest step. Take
//! your time!
//!
//! Return the moves that take a tower of size discs from peg from to peg
//! to, in order. A move is a Move such as Move { from: 0, to: 2 }: take the
//! top disc of peg 0 and put it on peg 2.
//!
//! Here's the trick. The largest disc has to move at some point. When it
//! does, all the smaller discs must be out of its way, on the spare peg:
//!
//! ```text
//!       1        |        |             |        |        |
//!      222       |        |             |        1        |
//!     33333      |        |           33333     222       |
//!   ---------------------------     ---------------------------
//!   the start                       the smaller discs go to the
//!                                   spare peg, here the middle one
//!
//!       |        |        |             |        |        1
//!       |        1        |             |        |       222
//!       |       222     33333           |        |      33333
//!   ---------------------------     ---------------------------
//!   the largest disc goes across    the smaller discs go on top
//! ```
//!
//! Moving the smaller discs is the same puzzle again, with one disc fewer.
//! So this function can call itself to solve it:
//!
//!   1. If size is 0, there's nothing to move: return an empty Vec.
//!   2. Find the spare peg: let spare = spare_of(from, to);
//!   3. Get the moves that take the size - 1 smaller discs from from to
//!      spare: solve(size - 1, from, spare).
//!   4. The move of the largest disc is Move { from, to }.
//!   5. Get the moves that take the smaller discs from spare to to, the
//!      same way as in 3.
//!   6. Return all the moves in one Vec, in that order.
//!
//! A function that calls itself is called recursive. Point 1 makes sure it
//! stops: each call has one disc fewer, until there are none left.
//!
//! Right now this moves the two smallest discs and stops, whatever the size.

use crate::step07_spare_of::spare_of;
use towers::model::Move;

pub fn solve(size: u32, from: usize, to: usize) -> Vec<Move> {
    // TODO: replace all of this.
    let spare = spare_of(from, to);
    vec![Move { from, to: spare }, Move { from, to }, Move { from: spare, to }]
}
