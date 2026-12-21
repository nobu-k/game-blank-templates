//! Step 4: count the sides of a box
//!
//! A box is a Box such as `Box { col: 1, row: 0 }`: the column and the row
//! of its top left dot. (`box` is a word Rust keeps for itself, so the box
//! is called `b` here.) These are its four sides:
//!
//! ```text
//! ·───·      top:    Line { dir: Dir::Across, col, row }
//! │   │      bottom: Line { dir: Dir::Across, col, row: row + 1 }
//! ·───·      left:   Line { dir: Dir::Down, col, row }
//!            right:  Line { dir: Dir::Down, col: col + 1, row }
//! ```
//!
//! Return how many of them are in `lines`, the lines drawn so far: a number
//! from 0 to 4. Your is_drawn from step 3 tells you whether a side is drawn.
//!
//! The game lights up every box with three sides drawn: whoever draws the
//! fourth side will take it. Right now this always says 0, so no box lights up.

use dotsandboxes::model::{Box, Dir, Line};

use crate::step03_is_drawn::is_drawn;

pub fn sides_drawn(lines: &[Line], b: Box) -> usize {
    // TODO: replace this line.
    0
}
