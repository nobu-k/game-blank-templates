//! Step 3: draw every line only once
//!
//! `lines` holds the lines drawn so far. Return true if `line` is one of
//! them, and false if it isn't.
//!
//! Two lines are the same when all three parts are: dir, col and row.
//!
//! ```text
//! Line { dir: Across, col: 1, row: 0 } and Line { dir: Across, col: 1, row: 0 }
//!     are the same line.
//! Line { dir: Across, col: 1, row: 0 } and Line { dir: Down, col: 1, row: 0 }
//!     are not: one goes to the right of the dot, the other down.
//! ```
//!
//! Line derives PartialEq (see model.rs), so `a == b` compares two lines
//! part by part. And a slice such as `lines` can look for an equal item
//! itself: `lines.contains(&line)`.
//!
//! Right now this always says false. So you can draw a line where there is
//! one already, and the computer sometimes picks a line that's drawn.

use dotsandboxes::model::Line;

pub fn is_drawn(lines: &[Line], line: Line) -> bool {
    // TODO: replace this line.
    false
}
