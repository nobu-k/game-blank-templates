//! Step 8: pass, or end the game
//!
//! After `player` has moved, it's usually the other player's turn. But a
//! player without a move has to pass, and when neither player can move, the
//! game is over. Return whose turn it is next:
//!
//! 1. Some(the other player), if they have a move;
//! 2. else Some(player) again, if they have a move: the other one passes;
//! 3. else None: the game is over.
//!
//! legal_moves tells you who has a move.
//!
//! Right now it's always the other player's turn. So when someone has no
//! move, the game gets stuck, and it never ends.

use reversi::model::{Board, Player};

use crate::step06_legal_moves::legal_moves;

pub fn next_player(board: &Board, player: Player) -> Option<Player> {
    // TODO: let players pass, and end the game.
    if player == Player::Yellow { Some(Player::Purple) } else { Some(Player::Yellow) }
}
