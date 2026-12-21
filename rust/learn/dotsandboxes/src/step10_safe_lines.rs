//! Step 10: play it safe
//!
//! The computer on Medium tries not to give boxes away. Drawing the third side
//! of a box gives it away: the other player draws the fourth and takes it.
//!
//! Return the lines that are safe to draw. Those are the lines that
//!
//!   - are not drawn yet, and
//!   - have fewer than 2 sides drawn in each of their boxes, so they don't
//!     make a third side.
//!
//! ```text
//! ·───·   ·
//! │              The top left box has 2 sides, so its other 2 sides
//! ·   ·   ·      aren't safe. The other 7 free lines are.
//!
//! ·   ·───·
//! ```
//!
//! Right now this returns an empty Vec, so the computer on Medium finds no
//! safe line and draws any line at all.

use dotsandboxes::model::Line;

use crate::step02_all_lines::all_lines;
use crate::step03_is_drawn::is_drawn;
use crate::step04_sides_drawn::sides_drawn;
use crate::step05_boxes_of::boxes_of;

pub fn safe_lines(lines: &[Line], size: i32) -> Vec<Line> {
    // TODO: replace this line.
    Vec::new()
}
