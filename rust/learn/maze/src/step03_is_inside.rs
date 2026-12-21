//! Step 3: stay in the maze
//!
//! Walk to the edge of the maze and keep going: you walk right off it! Before
//! every step, the game asks this function whether the square you'd step to
//! is in the maze at all.
//!
//! The maze is `size` squares wide and `size` squares high. Its columns are
//! numbered from 0 up to size - 1, and so are its rows. For size 4:
//!
//! ```text
//!            col 0  1  2  3
//!     row 0      .  .  .  .
//!     row 1      .  .  .  .
//!     row 2      .  .  .  .
//!     row 3      .  .  .  .
//! ```
//!
//! Return true if `cell` is one of those squares, and false if it isn't.
//!
//! `size` is a usize, which can't be below 0, and `cell.col` an i32, which
//! can: -1 is the column left of the maze. Rust only compares numbers of the
//! same type, so turn size into an i32 first: `let size = size as i32;`
//!
//! Right now this always says yes.

use maze::model::Cell;

pub fn is_inside(cell: Cell, size: usize) -> bool {
    // TODO: replace this line.
    true
}
