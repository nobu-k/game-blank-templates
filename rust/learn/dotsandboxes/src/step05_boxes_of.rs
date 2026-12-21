//! Step 5: find the boxes next to a line
//!
//! Every line is a side of two boxes, except the lines around the edge of the
//! board, which are a side of only one:
//!
//! ```text
//! ·───·───·
//! │   │ a │      The line ═══ is the bottom of box a, Box { col: 1, row: 0 },
//! ·───·═══·      and the top of box b, Box { col: 1, row: 1 }.
//! │   │ b │
//! ·───·───·      The line at the very top only has box a below it.
//! ```
//!
//!   - A line across is between the box above it, `Box { col, row: row - 1 }`,
//!     and the box below it, `Box { col, row }`.
//!   - A line down is between the box on its left, `Box { col: col - 1, row }`,
//!     and the box on its right, `Box { col, row }`.
//!
//! Return a Vec with the ones of these two boxes that are on the board: their
//! col and row are 0 or more, and less than `size`.
//!
//! Right now this returns an empty Vec, so the game can't tell which boxes a
//! line touches. Once it works, the game shows which boxes the line you point
//! at would take, but it won't get that quite right until the next step.

use dotsandboxes::model::{Box, Dir, Line};

pub fn boxes_of(line: Line, size: i32) -> Vec<Box> {
    // TODO: replace this line.
    Vec::new()
}
