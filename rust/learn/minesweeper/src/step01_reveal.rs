//! Step 1: reveal a square
//!
//! The board is a Vec of rows from top to bottom, and each row is a Vec of
//! squares from left to right:
//!
//! ```text
//!              col 0  1  2
//!       row 0      A  B  C        board = vec![ vec![A, B, C],
//!       row 1      D  E  F                     vec![D, E, F] ]
//! ```
//!
//! So the square at Cell { col: 2, row: 1 } is board[1][2], which is F.
//! Every square is a Square like this one:
//!
//! ```text
//! Square { is_mine: false, is_revealed: false, is_flagged: false }
//! ```
//!
//! Return the board with the square at cell revealed, and every other square
//! the same as before. A square with a flag stays covered: that's what the
//! flag is for.
//!
//! reveal gets the board itself, not a reference to it, so it's yours: you
//! may change it and give it back. Write let mut board = board; first, so
//! Rust lets you change it.
//!
//! Right now this gives the board back as it is, so clicking does nothing.

use minesweeper::model::{Board, Cell, Square};

pub fn reveal(board: Board, cell: Cell) -> Board {
    // TODO: replace this line.
    board
}
