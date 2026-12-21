//! Step 1: find the dark squares
//!
//! Checkers is played on the dark squares of a board with 8 rows and 8
//! columns. A cell names a square by its column and its row, both counted
//! from 0: Cell { col: 0, row: 0 } is the top left corner, and that square is
//! light. From there, light and dark take turns along every row and down
//! every column (# is dark):
//!
//! ```text
//!          col 0 1 2 3 4 5 6 7
//! row 0        . # . # . # . #
//! row 1        # . # . # . # .
//! row 2        . # . # . # . #
//! row 3        # . # . # . # .
//! ```
//!
//! Add up the column and the row of a few dark squares. What do you notice?
//!
//! Return true if `cell` is a dark square, and false if it's light.
//! cell.col is its column and cell.row its row, both i32 numbers. Later steps
//! also ask about cells off the board, such as Cell { col: 8, row: 1 } or
//! Cell { col: -1, row: 2 }. There is no square there at all, so return false
//! for those too. SIZE is 8, the number of rows and columns, but it's a
//! usize: SIZE as i32 turns it into an i32 you can compare with.
//!
//! The game asks this function about every square to color it. Right now it
//! always says false, so the board has no dark squares.

use checkers::model::{Cell, SIZE};

pub fn is_dark_square(cell: Cell) -> bool {
    // TODO: replace this line.
    false
}
