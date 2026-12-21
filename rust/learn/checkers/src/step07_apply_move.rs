//! Step 7: capture pieces and crown kings
//!
//! This function makes a move. It owns `board`, its own copy, and returns it
//! with the piece taken from mv.from and put on mv.to. (The move is called
//! mv because Rust keeps the word move for itself.) That part is already done
//! below. Two rules are missing:
//!
//!   1. A jump captures the piece it jumps over. When mv.captured is
//!      Some(cell), empty that square too.
//!   2. A piece that reaches the far row becomes a king: row 0 for yellow,
//!      row 7 (SIZE - 1) for blue. Put a crowned piece on mv.to instead:
//!      Piece { player: piece.player, is_king: true }. A king stays a king,
//!      wherever it goes.
//!
//! piece is None if no piece stands on mv.from, so check that it's Some
//! before you look at its player: if let Some(moved) = piece { … }.
//!
//! Right now pieces that are jumped stay on the board, and nobody is ever
//! crowned.

use checkers::model::{Board, Move, Piece, Player, SIZE};

pub fn apply_move(board: Board, mv: Move) -> Board {
    // TODO: take the captured piece off, and crown a piece on the far row.
    let mut board = board;
    let piece = board[mv.from.row as usize][mv.from.col as usize];
    board[mv.from.row as usize][mv.from.col as usize] = None;
    board[mv.to.row as usize][mv.to.col as usize] = piece;
    board
}
