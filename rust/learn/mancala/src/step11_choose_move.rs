//! Step 11: play smart
//!
//! This picks the pit that the computer sows on Medium. The code below picks
//! any pit with stones at random, as on Easy. Make it smarter:
//!
//! 1. Find the pits whose last stone lands in the store, so that the
//!    computer goes again: `sow` tells you where the last stone lands, and
//!    `is_extra_turn` whether that gives another turn.
//! 2. Find the pits that capture: after sowing, `capture` puts more stones
//!    in the store than there were.
//! 3. Pick at random from the first list if it isn't empty, else from the
//!    second, else from all pits with stones.
//!
//! `random` is a number from 0 up to, but not including, 1. So
//! `(random * pits.len() as f64) as usize` is a random place in `pits`,
//! and `pits.get(...)` gives the pit there. When `player` has no stones
//! left, the lists are empty, and `get` gives None.

use mancala::model::{Board, Player};

use crate::step01_pits_of::pits_of;
use crate::step02_store_of::store_of;
use crate::step04_sow::sow;
use crate::step05_is_extra_turn::is_extra_turn;
use crate::step07_capture::capture;

pub fn choose_move(board: &Board, player: Player, random: f64) -> Option<usize> {
    // TODO: go for another turn first, then for a capture.
    let pits: Vec<usize> = pits_of(player).into_iter().filter(|&pit| board[pit] > 0).collect();
    pits.get((random * pits.len() as f64) as usize).copied()
}
