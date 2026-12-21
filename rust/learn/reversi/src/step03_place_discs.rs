//! Step 3: put discs on the board
//!
//! Return the board with a disc of `player` on every cell in `cells`.
//! Whatever was on those squares before is replaced: that's how discs will
//! flip later on.
//!
//! ```text
//! row 3 of board:          . . . P Y . . .
//! place_discs(board, &[Cell { col: 2, row: 3 }], Player::Yellow)
//! row 3 of the result:     . . Y P Y . . .
//! ```
//!
//! This function gets the board itself, not a reference (&) to it. A board
//! is 64 small values, so Rust hands the function a copy: it may change that
//! copy and give it back, and the board it came from stays as it was. That
//! lets the computer try out moves without making them.
//!
//! When you click a square, the game calls this with that one cell. Right
//! now it returns `board` as it is, so clicking does nothing.

use reversi::model::{Board, Cell, Player};

pub fn place_discs(board: Board, cells: &[Cell], player: Player) -> Board {
    // TODO: replace this line.
    board
}
