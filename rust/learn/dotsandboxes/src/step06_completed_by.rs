//! Step 6: find the boxes a line completes
//!
//! A line completes a box when the box has three sides drawn already, and the
//! line is the fourth. `lines` are the lines drawn so far, and `line` is the
//! one you point at, which isn't drawn yet.
//!
//! ```text
//! ·───·───·
//! │   ║   │      The line ║ completes both boxes at the top,
//! ·───·───·      and the line ═══ completes the box at the bottom left.
//! │   │
//! ·═══·   ·
//! ```
//!
//! Return the boxes next to `line` (your boxes_of) that have three sides
//! drawn (your sides_drawn).
//!
//! Right now this returns every box next to the line. So when you point at a
//! line, the game shows your mark in the boxes on both sides, as if the line
//! would take them all.

use dotsandboxes::model::{Box, Line};

use crate::step04_sides_drawn::sides_drawn;
use crate::step05_boxes_of::boxes_of;

pub fn completed_by(lines: &[Line], line: Line, size: i32) -> Vec<Box> {
    // TODO: keep only the boxes that have three sides drawn already.
    boxes_of(line, size)
}
