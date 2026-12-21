//! Step 8: close the gaps
//!
//! When a column loses its last tile, an empty column stays behind:
//!
//! ```text
//! 1 . 2             1 2
//! 0 . 1     --->    0 1
//! ```
//!
//! Return the board without the empty columns. As in step 3, nothing has to
//! be moved: a column's position is its place in the Vec.
//!
//! This function gets the board itself, not a reference (&) to it. It owns
//! the board, so it may change it and give it back.

use samegame::model::Board;

pub fn close_gaps(board: Board) -> Board {
    // TODO: replace this line.
    board
}
