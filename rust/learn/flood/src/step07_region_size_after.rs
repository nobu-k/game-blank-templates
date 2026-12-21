//! Step 7: look ahead
//!
//! Before you pick a color, it helps to know what it would do. Return how
//! many squares your region would have after picking color:
//!
//! ```text
//!     board        after picking 1
//!     0 1 1 2      1 1 1 2
//!     0 2 1 2      1 2 1 2         The region has 7 squares now,
//!     3 3 1 0      3 3 1 0         so region_size_after(&board, 1) is 7.
//!     0 0 1 0      0 0 1 0
//! ```
//!
//! Your own functions do the work: paint the region in color with recolor,
//! then find the region on the board that makes, and count its squares.
//! recolor wants a board of its own, and board here is only borrowed:
//! board.clone() makes a copy to give it.
//!
//! Right now this gives back the size the region has now, as if no color
//! would ever add a square. The game uses this when you point at a color.

use flood::model::Board;

use crate::step03_recolor::recolor;
use crate::step04_region::region;

pub fn region_size_after(board: &Board, color: u8) -> usize {
    // TODO: replace this line.
    region(board).len()
}
