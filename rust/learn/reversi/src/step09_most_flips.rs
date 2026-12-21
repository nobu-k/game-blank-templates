//! Step 9: grab the most discs
//!
//! The computer on Medium is greedy: it plays the move that flips the most
//! discs. Return that move for `player`, or None if they have no move. If
//! several moves flip just as many, return the first of them in the Vec
//! from legal_moves.
//!
//! One way to do it: go through the moves and remember the best one so far
//! and how many discs it flips. Whenever a move flips more than that, it's
//! the new best.
//!
//! Right now this returns the first move in the Vec, the one nearest the
//! top, whatever it flips.

use reversi::model::{Board, Cell, Player};

use crate::step05_flips_for::flips_for;
use crate::step06_legal_moves::legal_moves;

pub fn most_flips(board: &Board, player: Player) -> Option<Cell> {
    // TODO: replace this line.
    legal_moves(board, player).first().copied()
}
