//! Step 4: lose a ball
//!
//! Return `true` once all of the ball has dropped out of the bottom of a
//! field `height` units high: its top edge, `ball.y - BALL_RADIUS`, is
//! further down than `height`. y grows downward, so further down means a
//! bigger number. Return `false` while any of the ball is still on the field.
//!
//! ```text
//! |                         |
//! |        (=======)        |
//! +-------------------------+   y is 360
//!           o                   ball.y is 362: not lost yet
//!
//!           o                   ball.y is 370: lost
//! ```
//!
//! Then the game takes a life and puts a new ball on the paddle.
//!
//! Right now this always says `false`, so a missed ball is gone for good.

use bricks::model::{BALL_RADIUS, Ball};

pub fn ball_lost(ball: Ball, height: f64) -> bool {
    // TODO: replace this line.
    false
}
