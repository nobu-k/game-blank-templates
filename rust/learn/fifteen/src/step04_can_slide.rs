//! Step 4: only next to the gap
//!
//! Right now any tile can jump into the gap, even from the other side of the
//! board. In a real puzzle only the tiles right next to the gap can slide:
//! above it, below it, left or right of it, but not diagonally.
//!
//! ```text
//!  5  1  3  4
//!  2  .  7  8      Tiles 1, 2, 7 and 6 can slide.
//!  9  6 10 12
//! 13 14 11 15
//! ```
//!
//! Return true if the tile at `index` can slide into the gap. Use your
//! `cell_of` to get the row and column of the tile and of the gap.
//!
//! Why not compare the indexes? Indexes 3 and 4 are next to each other in the
//! Vec, but 3 is at the end of row 0 and 4 at the start of row 1.

use crate::step01_cell_of::cell_of;
use crate::step02_find_gap::find_gap;

pub fn can_slide(tiles: &[u8], index: usize, size: usize) -> bool {
    // TODO: replace this line.
    true
}
