//! Step 5: notice the win
//!
//! You win when the whole board has one color. Return true when every square
//! has the same color as the top-left one, and false as soon as one doesn't.
//!
//! Right now this always says false: you can flood the whole board and
//! nothing happens.

use flood::model::{Board, CORNER};

use crate::step01_color_at::color_at;
use crate::step04_region::region;

pub fn is_one_color(board: &Board) -> bool {
    // TODO: replace this line.
    false
}
