//! Step 7: capture
//!
//! `board` is the board after `player` sowed, and `last` is where their
//! last stone landed. If `last` is one of their own pits, and it was empty
//! before, so it holds only that one stone now, they capture: that stone,
//! and all the stones in the pit across, go into their store.
//!
//! 1. If `last` isn't one of pits_of(player), or doesn't hold exactly 1
//!    stone, return `board` as it is.
//! 2. Otherwise add the stones in `last` and in the pit across to the
//!    player's store, and set both pits to 0.
//! 3. Return the board.
//!
//! Like `sow`, this gets its own copy of the board, so it may change it.
//!
//! `last` can be a store too, such as 13. Only ask for the pit across once
//! you know `last` is a pit: 12 - 13 is below zero, and a usize can't be.
//!
//! Right now this returns `board` as it is, so nobody ever captures.

use mancala::model::{Board, Player};

use crate::step01_pits_of::pits_of;
use crate::step02_store_of::store_of;
use crate::step06_opposite_pit::opposite_pit;

pub fn capture(board: Board, last: usize, player: Player) -> Board {
    // TODO: capture the stones across.
    board
}
