//! Step 4: sow the stones
//!
//! The game calls this when `player` picks `pit`. Take all the stones out
//! of that pit, and drop them one at a time into the pits after it, one
//! stone in each, going round as your `next_pit` says.
//!
//! Return two things: the new board, and `last`, the number of the pit or
//! store where the last stone landed. Sowing holds the two together:
//!
//! ```text
//! Sowing { board, last }
//! ```
//!
//! 1. Remember how many stones are in `pit`, then set it to 0.
//! 2. Start at `pit`. For each stone, go on to the next pit with
//!    `next_pit` and add 1 to it.
//! 3. Return the board, and where you ended up.
//!
//! This function gets the board itself, not a reference (&) to it. A board
//! is 14 small numbers, so Rust hands the function a copy: `let mut board =
//! board;` lets you change that copy, and the board the game holds stays as
//! it was.
//!
//! With 13 stones or more, they go all the way round and one lands back in
//! `pit`. That's fine: you emptied it first.
//!
//! Right now all the stones go straight into the player's store.

use mancala::model::{Board, Player, Sowing};

use crate::step02_store_of::store_of;
use crate::step03_next_pit::next_pit;

pub fn sow(board: Board, pit: usize, player: Player) -> Sowing {
    // TODO: drop the stones one at a time into the pits after this one.
    let mut board = board;
    board[store_of(player)] += board[pit];
    board[pit] = 0;
    Sowing { board, last: store_of(player) }
}
