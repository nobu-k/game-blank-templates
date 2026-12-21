//! Step 4: the rules of a jump
//!
//! The peg at from can jump to to when:
//!
//!   - there is a peg at from,
//!   - to is a hole on the board, and it's empty,
//!   - to is exactly two holes away: straight up, down, left or right,
//!     never diagonally,
//!   - there is a peg in the hole in between.
//!
//! Seen from the left, with the peg at from first:
//!
//! ```text
//! o o .      yes: over a peg into an empty hole
//! o . .      no: there's no peg to jump over
//! o o o      no: the hole it would land in has a peg
//! o o o .    no: the empty hole is three holes away
//! ```
//!
//! Right now only the first two rules are checked, so a peg can move to any
//! empty hole. Add the other two:
//!
//!   1. Work out how many columns apart from and to are, without a minus
//!      sign: (to.col - from.col).abs(). Do the same for the rows.
//!   2. Unless that's 2 columns and 0 rows, or 0 columns and 2 rows, return
//!      false.
//!   3. Return the test that's there now, and (&&) whether there is a peg at
//!      middle_of(from, to).
//!
//! Why check the distance first? Halfway between two cells three apart is no
//! cell at all. But (0 + 3) / 2 gives 1 anyway, and that hole may well have a
//! peg in it.

use crate::step01_is_on_board::is_on_board;
use crate::step02_peg_at::peg_at;
use crate::step03_middle_of::middle_of;
use pegsolitaire::model::{Board, Cell};

pub fn can_jump(board: &Board, from: Cell, to: Cell) -> bool {
    // TODO: allow only real jumps.
    peg_at(board, from) && is_on_board(to) && !peg_at(board, to)
}
