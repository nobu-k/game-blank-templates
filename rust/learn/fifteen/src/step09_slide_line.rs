//! Step 9: slide a whole line
//!
//! A click on a tile in the gap's row or column slides that tile and every
//! tile between it and the gap, all at once:
//!
//! ```text
//!  5  1  3  4               5  1  3  4
//!  2  .  7  8    click 8    2  7  8  .
//!  9  6 10 12   -------->   9  6 10 12
//! 13 14 11 15              13 14 11 15
//! ```
//!
//! Right now only a tile next to the gap moves. A line is like pressing an
//! arrow key a few times, and you know how to do that:
//!
//! ```text
//! 1. Get the cells of the gap and of the tile at index with cell_of.
//! 2. If they're in neither the same row nor the same column, nothing moves:
//!    return tiles.
//! 3. The tiles move towards the gap. This is the direction:
//!      Direction { row: (gap.row - tile.row).signum(), col: (gap.col - tile.col).signum() }
//!    x.signum() is -1 if x is negative, 1 if it's positive and 0 if it's 0.
//! 4. Count how many tiles move: the number of steps from the gap to the tile.
//! 5. That many times, slide the tile that tile_for_arrow picks for that
//!    direction.
//! 6. Return the result.
//! ```

use fifteen::model::{Direction, Tiles};

use crate::step01_cell_of::cell_of;
use crate::step02_find_gap::find_gap;
use crate::step03_slide::slide;
use crate::step04_can_slide::can_slide;
use crate::step08_tile_for_arrow::tile_for_arrow;

pub fn slide_line(tiles: Tiles, index: usize, size: usize) -> Tiles {
    // TODO: replace this line.
    if can_slide(&tiles, index, size) { slide(tiles, index) } else { tiles }
}
