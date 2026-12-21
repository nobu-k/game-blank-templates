//! Step 4: press a light
//!
//! Pressing a light switches it and its neighbors:
//!
//! ```text
//! . . .                                            . # .
//! . . .   press(board, Cell { col: 1, row: 1 })    # # #
//! . . .                                     --->   . # .
//! ```
//!
//! Right now a press switches only the light itself. Return the board after
//! the whole press: flip the light at `cell`, then flip each of its neighbors,
//! one after the other. Each flip takes the board the one before gave back:
//!
//! ```text
//! let mut board = flip(board, cell);
//! board = flip(board, ...);
//! ```
//!
//! neighbors_of gives you the neighbors, and `for neighbor in list { ... }`
//! goes through a Vec one by one.

use lightsout::model::{Board, Cell};

use crate::step02_flip::flip;
use crate::step03_neighbors_of::neighbors_of;

pub fn press(board: Board, cell: Cell) -> Board {
    // TODO: flip the neighbors too.
    flip(board, cell)
}
