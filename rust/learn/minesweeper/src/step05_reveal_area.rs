//! Step 5: open whole areas at once
//!
//! A square with no mines around it shows no number, and all its neighbors
//! are safe. So the game reveals them for you. If one of them has no mines
//! around it either, its neighbors open too, and so on:
//!
//! ```text
//!     . . . . .                     0 0 0 0 0
//!     . . . . .                     0 0 1 1 1
//!     . . . * .        --->         0 0 1 * .
//!     . . . . .                     1 1 1 . .
//!     * . . . .                     * . . . .
//!
//!         reveal_area(board, Cell { col: 0, row: 0 })
//! ```
//!
//! (. is a covered square, * a covered mine, and a digit a revealed square
//! with its number. The game shows 0 as an empty square.)
//!
//! This is the biggest step. Take your time! One way to do it:
//!
//! ```text
//! 1. Look up the square at cell: let square = board[cell.row][cell.col];
//!    If it's revealed already or has a flag, return board as it is.
//! 2. Reveal it with your reveal from step 1. Keep the new board in a
//!    variable: let mut next = reveal(board, cell);
//! 3. If the square has a mine, or count_mines_around(&next, cell) isn't 0,
//!    return next.
//! 4. Otherwise, for each neighbor: next = reveal_area(next, neighbor);
//! 5. Return next.
//! ```
//!
//! A function that calls itself is called recursive. What would happen
//! without the first part of 1? (If the program stops with "stack overflow",
//! that's what happened.)
//!
//! Right now this reveals only the one square.

use minesweeper::model::{Board, Cell};

use crate::step01_reveal::reveal;
use crate::step02_neighbors_of::neighbors_of;
use crate::step04_count_mines_around::count_mines_around;

pub fn reveal_area(board: Board, cell: Cell) -> Board {
    // TODO: replace this line.
    reveal(board, cell)
}
