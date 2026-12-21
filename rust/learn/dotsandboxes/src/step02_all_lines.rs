//! Step 2: list every line
//!
//! Return all the lines that can be drawn on a board of `size` × `size`
//! boxes. A board of 2 × 2 boxes has 3 × 3 dots and 12 lines:
//!
//! ```text
//! ·───·───·      6 lines across: 2 in each of the 3 rows of dots.
//! │   │   │
//! ·───·───·      6 lines down: 3 in each of the 2 rows of boxes.
//! │   │   │
//! ·───·───·
//! ```
//!
//! So there are `size + 1` rows of lines across, with `size` lines in each.
//! And there are `size` rows of lines down, with `size + 1` lines in each.
//!
//! Make an empty Vec with `let mut lines = Vec::new();`, fill it with loops
//! and return it. Add each line with
//! `lines.push(Line { dir: Dir::Across, col, row });`. (`col, row` is short
//! for `col: col, row: row`.) `0..size` counts 0, 1, 2 and so on up to
//! size - 1, and `0..=size` up to size. The order of the lines doesn't matter.
//!
//! The game draws a faint guide for each line in this Vec, and the computer
//! picks its lines from it. Right now the Vec is empty, so there are no
//! guides, and the computer can't find a line to draw.

use dotsandboxes::model::{Dir, Line};

pub fn all_lines(size: i32) -> Vec<Line> {
    // TODO: replace this line.
    Vec::new()
}
