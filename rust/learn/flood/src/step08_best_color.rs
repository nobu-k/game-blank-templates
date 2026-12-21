//! Step 8: find a hint
//!
//! Return the color that makes your region biggest. Try every color from 0 up
//! to, but not including, COLORS (that's 6), and keep the one for which
//! region_size_after is largest. When two colors tie, keep the lower number.
//!
//! Right now this always says 0, so the Hint button always suggests red.
//!
//! One way to do it:
//!
//! ```text
//!   1. Start with best = 0 and best_size = region_size_after(board, 0).
//!   2. Loop over the other colors. When one makes the region bigger than
//!      best_size, remember that color and its size.
//!   3. Return best.
//! ```
//!
//! This picks the color that does the most right now. That is often good,
//! but not always: a small step can open the way to a big area. Play by hints
//! alone and see whether you get there within the moves.

use flood::model::{Board, COLORS};

use crate::step07_region_size_after::region_size_after;

pub fn best_color(board: &Board) -> u8 {
    // TODO: replace this line.
    0
}
