//! Step 1: is this light on?
//!
//! The board is a Vec of rows from top to bottom, and each row is a Vec of
//! lights from left to right. A light is true when it is on:
//!
//! ```text
//!            col 0  1  2
//!     row 0      #  .  .        board = vec![vec![true,  false, false],
//!     row 1      #  .  #                     vec![true,  false, true ],
//!     row 2      .  .  .                     vec![false, false, false]]
//! ```
//!
//! So board[1] is the middle row, and board[1][2] is the last light in that
//! row: Cell { col: 2, row: 1 }.
//!
//! Return whether the light at the given column and row is on. The game reads
//! every light through this function. Right now it says that every light is
//! off, so the whole board stays dark.
//!
//! cell.col and cell.row are i32s, which can be negative, but a Vec index is a
//! usize. `as usize` turns one into the other. The game only asks about cells
//! that are on the board.

use lightsout::model::{Board, Cell};

pub fn is_lit(board: &Board, cell: Cell) -> bool {
    // TODO: replace this line.
    false
}
