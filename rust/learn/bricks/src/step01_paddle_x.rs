//! Step 1: keep the paddle on the field
//!
//! The field is 480 units wide and 360 high. x counts from the left wall to
//! the right, and y from the top down, the way the screen does:
//!
//! ```text
//! (0, 0) ------------------------------ (480, 0)
//!   |                                       |
//!   |                  o                    |
//!   |              (=======)                |
//! (0, 360) ---------------------------- (480, 360)
//! ```
//!
//! The paddle goes where you point with the mouse, or where the arrow keys
//! push it. That place is `target`, and the game asks this function where the
//! middle of the paddle should go.
//!
//! Return `target`, but keep the whole paddle on a field `width` units wide.
//! The paddle is PADDLE_WIDTH (72.0) wide, so its middle can't go further
//! left than 36.0, or further right than `width - 36.0`:
//!
//! ```text
//! paddle_x(240.0, 480.0)   is 240.0
//! paddle_x(10.0, 480.0)    is 36.0
//! paddle_x(470.0, 480.0)   is 444.0
//! ```
//!
//! Right now this returns `target` as it is, so the paddle slides half off
//! the field at the walls, and all the way off with the keys.

use bricks::model::PADDLE_WIDTH;

pub fn paddle_x(target: f64, width: f64) -> f64 {
    // TODO: keep the paddle on the field.
    target
}
