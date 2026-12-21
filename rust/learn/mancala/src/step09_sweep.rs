//! Step 9: sweep up
//!
//! When the game is over, each player puts the stones left in their own
//! pits into their own store. Return the board after that: every pit is
//! empty, and each store has the stones of its player's pits added to it.
//!
//! PLAYERS is [Player::Green, Player::Purple], so `for player in PLAYERS`
//! runs your code for both. This gets its own copy of the board, so it may
//! change it: `let mut board = board;`.
//!
//! Right now this returns `board` as it is: when the game ends, the stones
//! left in the pits stay there and count for nobody.

use mancala::model::{Board, PLAYERS};

use crate::step01_pits_of::pits_of;
use crate::step02_store_of::store_of;

pub fn sweep(board: Board) -> Board {
    // TODO: replace this line.
    board
}
