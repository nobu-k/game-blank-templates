//! Step 6: turn the board
//!
//! You could write sliding right, up and down all over again. But there's a
//! trick: turn the board until your arrow points left, move it left, and
//! turn it back. Then move_left does all the work.
//!
//! Return the board turned a quarter turn clockwise, the way the hands of a
//! clock go round:
//!
//! ```text
//!  1  2  3  4             13  9  5  1
//!  5  6  7  8    --->     14 10  6  2
//!  9 10 11 12             15 11  7  3
//! 13 14 15 16             16 12  8  4
//! ```
//!
//! Look at the left column, 1 5 9 13. Read from the bottom up, it's the new
//! top row. The next column, read from the bottom up, is the next row, and
//! so on. Make a new board.
//!
//! Right now this doesn't turn anything. The right arrow already uses it: it
//! turns the board twice (so the right edge is on the left), moves left and
//! turns it back twice. Until rotate works, the right arrow slides the tiles
//! left.

use doubles::model::Board;

pub fn rotate(board: &Board) -> Board {
    // TODO: replace this line.
    board.clone()
}
