//! Step 1: from a place in the list to a row and a column
//!
//! The puzzle keeps its tiles in one long Vec, row by row from the top. These
//! are the places in the Vec of a 4 × 4 puzzle, called indexes:
//!
//! ```text
//!  0  1  2  3      row 0
//!  4  5  6  7      row 1
//!  8  9 10 11      row 2
//! 12 13 14 15      row 3
//! ```
//!
//! So index 6 is in row 1, column 2. Columns count from 0 on the left.
//!
//! Return the row and the column of `index` in a puzzle `size` tiles wide, as
//! a Cell: `Cell { row: 1, col: 2 }`. The game uses it to put every tile in
//! its place. Right now it puts all of them in row 0, one after the other, so
//! only four fit on the board. (Tile 1 is missing too, but that's for step 2.)
//!
//! The 8 Puzzle is 3 tiles wide, so use `size`, not 4.
//!
//! index and size are a usize, the type Rust uses for places in a Vec, but a
//! Cell holds i32 numbers, which can also be negative. `x as i32` turns a
//! usize into an i32.

use fifteen::model::Cell;

pub fn cell_of(index: usize, size: usize) -> Cell {
    // TODO: replace this line.
    Cell { row: 0, col: index as i32 }
}
