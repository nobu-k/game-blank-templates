//! Step 9: end the game
//!
//! You lose when it's your turn and you can't move: when you have no pieces
//! left, or when all of them are stuck.
//!
//! `player` is the one whose turn it is. If `player` has no legal move,
//! return the other player, the winner, as Some(…). Otherwise nobody has won
//! yet: return None.
//!
//! Right now nobody ever wins, so a game in which someone can't move gets
//! stuck instead of ending.

use checkers::model::{Board, Player};

use crate::step08_legal_moves::legal_moves;

pub fn winner(board: &Board, player: Player) -> Option<Player> {
    // TODO: replace this line.
    None
}
