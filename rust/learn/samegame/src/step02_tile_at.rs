//! Step 2: look up a tile
//!
//! The board is a Vec of columns from left to right, and a column is a Vec of
//! tiles from bottom to top:
//!
//! ```text
//! row 1    D  .  F      board = vec![ vec![A, D],  vec![B],  vec![C, F] ]
//! row 0    A  B  C
//!         col 0  1  2
//! ```
//!
//! So Cell { col: 2, row: 1 } is F, which is board[2][1].
//!
//! Return Some(tile) with the tile at the given cell, or None if there is none.
//!
//! Watch out: col and row can be anything, even -1 or 99, and that must not
//! crash. board[99] stops the program with "index out of bounds", but
//! board.get(99) gives None instead. And a Vec index is a usize, which can't
//! be negative, so deal with negative numbers first.

use samegame::model::{Board, Cell, Tile};

pub fn tile_at(board: &Board, cell: Cell) -> Option<Tile> {
    // TODO: replace this line.
    None
}
