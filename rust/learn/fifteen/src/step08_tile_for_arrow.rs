//! Step 8: the arrow keys
//!
//! An arrow key slides the tile next to the gap that way. The left arrow takes
//! the tile right of the gap and slides it left:
//!
//! ```text
//!  5  1  3  4               5  1  3  4
//!  2  .  7  8     left      2  7  .  8
//!  9  6 10 12   ------->    9  6 10 12
//! 13 14 11 15              13 14 11 15
//! ```
//!
//! `direction` is the way the arrow points, as a step in rows and columns:
//!
//! ```text
//! left   Direction { row: 0, col: -1 }      up     Direction { row: -1, col: 0 }
//! right  Direction { row: 0, col: 1 }       down   Direction { row: 1, col: 0 }
//! ```
//!
//! Return Some(index) with the index of the tile that slides: start at the gap
//! and go one step the other way. If that's off the board there is no such
//! tile, so return None.
//!
//! Right now this always returns None, so the arrow keys do nothing.

use fifteen::model::Direction;

use crate::step01_cell_of::cell_of;
use crate::step02_find_gap::find_gap;

pub fn tile_for_arrow(tiles: &[u8], direction: Direction, size: usize) -> Option<usize> {
    // TODO: replace this line.
    None
}
