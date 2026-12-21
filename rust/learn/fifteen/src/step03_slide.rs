//! Step 3: slide a tile into the gap
//!
//! Return the tiles with the tile at `index` and the gap swapped. Here is the
//! solved puzzle, and the result for index 14:
//!
//! ```text
//!  1  2  3  4                    1  2  3  4
//!  5  6  7  8                    5  6  7  8
//!  9 10 11 12    slide(tiles,    9 10 11 12
//! 13 14 15  .       14)   --->  13 14  . 15
//! ```
//!
//! Your `find_gap` knows where the gap is.
//!
//! This function gets the tiles themselves, not a reference (&) to them. It
//! owns them, so it may change them and give them back.
//!
//! Right now this returns `tiles` as they are, so clicking does nothing. Don't
//! check whether the tile is next to the gap: that's step 4.

use fifteen::model::Tiles;

use crate::step02_find_gap::find_gap;

pub fn slide(tiles: Tiles, index: usize) -> Tiles {
    // TODO: replace this line.
    tiles
}
