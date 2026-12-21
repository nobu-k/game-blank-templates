//! Step 4: count the mines around a square
//!
//! Every revealed square shows a number, and right now that's how many
//! neighbors it has. Return how many of them have a mine instead.
//!
//! Your neighbors_of finds the neighbors. A board has as many rows as
//! columns, so board.len() is its size. The square at cell itself doesn't
//! count, even if it has a mine.

use minesweeper::model::{Board, Cell};

use crate::step02_neighbors_of::neighbors_of;

pub fn count_mines_around(board: &Board, cell: Cell) -> usize {
    // TODO: count only the neighbors with a mine.
    neighbors_of(cell, board.len()).len()
}
