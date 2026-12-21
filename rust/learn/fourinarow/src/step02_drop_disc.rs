//! Step 2: drop a disc
//!
//! Return the board with `disc` in column `col`, in the row where it
//! lands. lowest_empty_row from step 1 tells you which row that is. If the
//! column is full, return the board as it is.
//!
//! This function gets the board itself, not a reference (&) to it. A board
//! is 42 small values, so Rust hands the function a copy: it may change that
//! copy and give it back, and the board it came from stays as it was. That
//! matters later on, when the computer tries out moves on copies of the
//! board: the real board must stay as it is.
//!
//! In the game, the columns are numbered 1 to 7, so the key 1 drops a disc
//! into column 0.
//!
//! Right now this returns the board as it is, so clicking a column does
//! nothing.

use fourinarow::model::{Board, Disc};

use crate::step01_lowest_empty_row::lowest_empty_row;

pub fn drop_disc(board: Board, col: usize, disc: Disc) -> Board {
    // TODO: replace this line.
    board
}
