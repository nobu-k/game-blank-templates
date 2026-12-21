//! Step 2: switch one light
//!
//! Return the board with the light at `cell` switched: on becomes off, and
//! off becomes on. Every other light stays as it was.
//!
//! ```text
//! . # .                                           . # .
//! # # #   flip(board, Cell { col: 0, row: 1 })    . # #
//! . # .                                    --->   . # .
//! ```
//!
//! This function gets the board itself, not a reference (&) to it. It owns
//! the board, so it may change it and give it back. The game gives it a copy,
//! so Restart can still go back to the board the game started with.
//!
//! The cell can also be off the board, such as Cell { col: -1, row: 0 }. Then
//! nothing is switched: give the board back as it is. board[row][col] with a
//! row or column that isn't there stops the program with "index out of
//! bounds", so check first.
//!
//! Right now this gives the board back unchanged, so pressing a light does
//! nothing.

use lightsout::model::{Board, Cell};

pub fn flip(board: Board, cell: Cell) -> Board {
    // TODO: replace this line.
    board
}
