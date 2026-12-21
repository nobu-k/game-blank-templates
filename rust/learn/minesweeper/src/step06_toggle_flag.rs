//! Step 6: plant flags
//!
//! Flags mark the squares where you think a mine is. Return the board with a
//! flag on the square at cell if it had none, and none if it had one. Only
//! covered squares can have a flag: if the square is revealed, leave it as
//! it is.
//!
//! As in step 1, the board is yours to change and give back.
//!
//! Right now right-clicking does nothing.

use minesweeper::model::{Board, Cell};

pub fn toggle_flag(board: Board, cell: Cell) -> Board {
    // TODO: replace this line.
    board
}
