//! Step 11: think one move ahead
//!
//! This is the brain of the computer on Medium, and the biggest step. Take
//! your time!
//!
//! Right now Medium plays like Easy: it picks any legal move at random, and
//! so it walks into your jumps. Make it look one move ahead instead. For each
//! of its moves, it imagines your best answer, and counts the pieces after
//! it. Then it plays the move where that count is best for it.
//!
//!   1. Work out `other`, the other player.
//!   2. Make an empty Vec `best` for the best moves so far, and a variable
//!      `best_score` that starts at i32::MIN, the lowest i32 there is.
//!   3. For each `mv` in legal_moves(board, player):
//!      - `after` is the board after the move: apply_move(*board, mv).
//!        (*board is a copy of the board, for apply_move to own.)
//!      - The score of the move starts at i32::MAX, the highest i32. For
//!        each `reply` in legal_moves(&after, other), count the pieces on
//!        apply_move(after, reply): player's pieces minus other's. If that's
//!        lower than the score, it's the new score. (If other has no reply
//!        at all, the score stays at i32::MAX: that move wins!)
//!      - If the score is higher than best_score, start best afresh with
//!        only this move. If it's equal, add the move to best. Either way,
//!        best_score becomes the score.
//!   4. Return a random move from best, as the code below does from moves,
//!      or None if best is empty.
//!
//! counts.of(player) is the count for player, a usize. Subtracting a bigger
//! usize from a smaller one panics, so turn both into i32 first:
//! counts.of(player) as i32 - counts.of(other) as i32.
//!
//! random is from 0 up to, but not including, 1, so
//! (random * moves.len() as f64) as usize is a random position in moves.
//!
//! In the checks, + is where the move starts, * where it ends and x the
//! piece it captures.

use checkers::model::{Board, Move, Player};

use crate::step07_apply_move::apply_move;
use crate::step08_legal_moves::legal_moves;
use crate::step10_count_pieces::count_pieces;

pub fn choose_move(board: &Board, player: Player, random: f64) -> Option<Move> {
    // TODO: choose from the best moves only.
    let moves = legal_moves(board, player);
    moves.get((random * moves.len() as f64) as usize).copied()
}
