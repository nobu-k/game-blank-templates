//! Step 2: move the ball
//!
//! The ball knows where its middle is, `x` and `y`, and how fast it goes:
//! `vx` units a second to the right, and `vy` units a second down. A
//! negative `vx` means it goes left, and a negative `vy` that it goes up.
//! This ball goes right and up:
//!
//! ```text
//! Ball { x: 100.0, y: 200.0, vx: 150.0, vy: -200.0 }
//! ```
//!
//! The game calls this function many times a second, with the `seconds`
//! that went by. Return the ball moved on by that much time. In 0.5 seconds,
//! the ball above goes 75 to the right and 100 up:
//!
//! ```text
//! Ball { x: 175.0, y: 100.0, vx: 150.0, vy: -200.0 }
//! ```
//!
//! Its speed, `vx` and `vy`, stays the same.
//!
//! Right now this returns the ball as it is, so a launched ball hangs in the
//! air. `Ball { x: 5.0, ..ball }` makes a new Ball with another `x`, and
//! everything after `..` taken from `ball`: the same `y`, `vx` and `vy`.
//! You can set more than one field before the `..`.

use bricks::model::Ball;

pub fn move_ball(ball: Ball, seconds: f64) -> Ball {
    // TODO: move the ball.
    ball
}
