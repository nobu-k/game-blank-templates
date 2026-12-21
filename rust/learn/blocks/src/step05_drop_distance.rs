//! Step 5: see where it lands
//!
//! Space drops the piece straight down, and an outline shows where it will
//! land. Both need to know how far down the piece can go. Return how many rows
//! it can move down and still fit:
//!
//! ```text
//! . # # # .
//! . . # . .
//! . . . . .      Here the answer is 2. One row more,
//! . . . . .      and the lowest # would be on a J.
//! . J J J .
//! ```
//!
//! One way: start a counter at 0. As long as the piece moved down one row more
//! than the counter still fits, add 1 to the counter. Then return the counter.
//! Your `move_piece`, `cells_of` and `fits` do all the work.
//!
//! A while loop that never stops freezes the game. To be safe, also stop when
//! the counter reaches ROWS: no piece can fall further than that.
//!
//! Right now this returns 0, so Space locks the piece right where it is, in
//! mid-air.

use blocks::model::{Piece, ROWS, Well};

use crate::step01_move_piece::move_piece;
use crate::step02_cells_of::cells_of;
use crate::step03_fits::fits;

pub fn drop_distance(well: &Well, piece: Piece) -> i32 {
    // TODO: count how far the piece can fall.
    0
}
