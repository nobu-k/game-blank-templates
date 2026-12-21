//! Step 6: notice a draw
//!
//! When every square has a mark and nobody has three in a row, the game is a
//! draw. The game already knows about winners. Now it needs to know when the
//! board is full.
//!
//! Return true if no square is empty any more, and false if one is.
//!
//! Right now the board is never full, so a game without a winner never ends.

use tictactoe::model::Board;

use crate::step03_empty_squares::empty_squares;

pub fn is_full(board: &Board) -> bool {
    // TODO: replace this line.
    false
}
