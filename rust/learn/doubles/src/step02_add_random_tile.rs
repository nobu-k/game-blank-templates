//! Step 2: drop in a new tile
//!
//! A game starts with two tiles, and after every move another one appears,
//! on a random empty square. Most of them are 2s, but about one in ten is a 4.
//!
//! Right now this always puts a 2 on the first empty square, so every game
//! starts with two 2s in the top left corner. Make it random:
//!
//!   1. Pick a random square from cells. Each call to random() gives a new
//!      random number from 0 up to, but not including, 1, such as 0.7316.
//!      Multiply it by the number of cells and drop everything after the
//!      decimal point, and you have a random index into cells.
//!   2. Call random() once more for the number on the tile: if it is less
//!      than 0.9, put a 2 there, and otherwise a 4.
//!
//! This function owns the board it gets, so it may put the tile straight on
//! it and give it back.

use doubles::model::Board;

use crate::step01_empty_cells::empty_cells;

pub fn add_random_tile(board: Board, random: &mut dyn FnMut() -> f64) -> Board {
    let cells = empty_cells(&board);
    if cells.is_empty() {
        return board;
    }
    // TODO: pick a random square, and put a 4 there one time in ten.
    let cell = cells[0];
    let mut board = board;
    board[cell.row][cell.col] = 2;
    board
}
