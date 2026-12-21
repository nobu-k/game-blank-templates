//! Step 8: jumping is a must
//!
//! In checkers you can't skip a jump. If any of your pieces can jump, you
//! have to jump, with one of them. Only when none can jump may you make a
//! simple move.
//!
//! The loops below go over every square, and collect the simple moves and
//! the jumps of all of `player`'s pieces in one Vec. Change them so that the
//! function returns only the jumps when there are any, and the simple moves
//! when there are none.
//!
//! The game asks this function which moves are allowed: it rings the pieces
//! that can move, and the computer picks its moves from this list. Right now
//! you may skip a jump, and so may the computer.

use checkers::model::{Board, Cell, Move, Player, SIZE};

use crate::step03_piece_at::piece_at;
use crate::step05_simple_moves::simple_moves;
use crate::step06_jumps_from::jumps_from;

pub fn legal_moves(board: &Board, player: Player) -> Vec<Move> {
    // TODO: return only the jumps when there are any.
    let mut moves = Vec::new();
    for row in 0..SIZE as i32 {
        for col in 0..SIZE as i32 {
            let cell = Cell { col, row };
            if piece_at(board, cell).is_some_and(|piece| piece.player == player) {
                moves.extend(simple_moves(board, cell));
                moves.extend(jumps_from(board, cell));
            }
        }
    }
    moves
}
