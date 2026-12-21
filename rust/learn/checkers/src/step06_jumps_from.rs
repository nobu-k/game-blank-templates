//! Step 6: find the jumps
//!
//! A piece can jump over a piece of the other player that stands right next
//! to it, in one of its directions, onto the empty square just beyond. The
//! piece it jumps over is captured. Here the yellow piece on + can jump up
//! and to the right, over the b, onto *:
//!
//! ```text
//!          col 0 1 2 3
//! row 0        . . . *
//! row 1        . . b .
//! row 2        . + . .
//! ```
//!
//! A jump is a move whose captured is the cell of the piece it jumps over:
//!
//! ```text
//! Move {
//!     from: Cell { col: 1, row: 2 },
//!     to: Cell { col: 3, row: 0 },
//!     captured: Some(Cell { col: 2, row: 1 }),
//! }
//! ```
//!
//! Return the jumps of the piece at `cell`. It works much like
//! simple_moves, with two cells in each direction: over, one step away, and
//! to, two steps away. There is a jump when:
//!
//!   - a piece of the other player stands on over, and
//!   - to is a dark square, and nothing stands on it.
//!
//! In the checks, + marks where jumps start, * where they end, and x the
//! pieces they capture.
//!
//! Right now this always returns an empty Vec, so no piece can jump.

use checkers::model::{Board, Cell, Move};

use crate::step01_is_dark_square::is_dark_square;
use crate::step03_piece_at::piece_at;
use crate::step04_forward_directions::forward_directions;

pub fn jumps_from(board: &Board, cell: Cell) -> Vec<Move> {
    // TODO: replace this line.
    Vec::new()
}
