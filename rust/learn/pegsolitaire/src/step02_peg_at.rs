//! Step 2: is there a peg?
//!
//! The board is a Vec of rows from top to bottom, and each row is a Vec of
//! holes from left to right, true where a hole has a peg in it:
//!
//! ```text
//! board = vec![
//!     vec![false, false, true, true,  true, false, false],    row 0
//!     ...
//!     vec![true,  true,  true, false, true, true,  true ],    row 3
//!     ...
//! ]
//! ```
//!
//! So board[3][2] is the peg left of the center: Cell { col: 2, row: 3 }. The
//! corners have no holes, and are always false.
//!
//! Return whether there is a peg at cell. The game draws every peg through
//! this function. Right now it says there is none, so the board looks empty.
//!
//! Watch out: col and row can be anything, even -1 or 99, and asking about
//! them must not crash. There's no peg out there. board[99] stops the program
//! with "index out of bounds", but board.get(99) gives None instead. And a Vec
//! index is a usize, which can't be negative, so deal with negative numbers
//! first.

use pegsolitaire::model::{Board, Cell};

pub fn peg_at(board: &Board, cell: Cell) -> bool {
    // TODO: replace this line.
    false
}
