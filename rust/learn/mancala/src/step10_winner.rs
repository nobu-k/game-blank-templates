//! Step 10: who won?
//!
//! Return the player with more stones in their store: Some(Player::Green)
//! or Some(Player::Purple). If both stores hold as many, it's a draw:
//! return None.
//!
//! Right now this always returns None, so every game ends in a draw.

use mancala::model::{Board, Player};

use crate::step02_store_of::store_of;

pub fn winner(board: &Board) -> Option<Player> {
    // TODO: replace this line.
    None
}
