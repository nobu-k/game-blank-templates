//! Step 5: find the simple moves
//!
//! A move without a jump takes a piece one diagonal step, in one of its
//! directions, onto an empty dark square. A move looks like this:
//!
//! ```text
//! Move { from: Cell { col: 2, row: 5 }, to: Cell { col: 3, row: 4 }, captured: None }
//! ```
//!
//! captured is for jumps, which come in the next step. Here it's always None.
//!
//! Return the moves of the piece at `cell`, or an empty Vec if there is no
//! piece. One way to do it:
//!
//!   1. Look up the piece with piece_at. If it's None, return Vec::new().
//!      let Some(piece) = piece_at(board, cell) else { return Vec::new() };
//!      does both: after it, piece is the piece itself.
//!   2. Make an empty Vec for the moves: let mut moves = Vec::new();
//!   3. For each direction in forward_directions(piece), work out the cell
//!      one step away: Cell { col: cell.col + direction.col, row: … }.
//!   4. If that cell is a dark square and nothing stands on it, push a move
//!      to it. Remember: is_dark_square says false off the board, but
//!      piece_at says None there, just as on an empty square.
//!   5. Return the moves.
//!
//! In the checks, + marks where moves start and * where they end.
//!
//! Right now this always returns an empty Vec, so no piece can move.

use checkers::model::{Board, Cell, Move};

use crate::step01_is_dark_square::is_dark_square;
use crate::step03_piece_at::piece_at;
use crate::step04_forward_directions::forward_directions;

pub fn simple_moves(board: &Board, cell: Cell) -> Vec<Move> {
    // TODO: replace this line.
    Vec::new()
}
