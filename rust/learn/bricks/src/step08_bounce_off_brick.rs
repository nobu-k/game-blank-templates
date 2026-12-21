//! Step 8: bounce off a brick
//!
//! When the ball hits a brick, it bounces back out of the side it came in
//! through. Which side is that? The ball moves only a little at a time, so it
//! never gets far into the brick. The side it came through is the side it
//! reaches least far past:
//!
//! ```text
//!                from_top
//!            +-------------+
//!  from_left |    brick    | from_right
//!            +---------[o]-+
//!               from_bottom      the least, so the ball came from below
//! ```
//!
//! One way to do it:
//!
//! ```text
//! 1. Work out how far the ball reaches past each side:
//!      let from_left = ball.x + BALL_RADIUS - brick.x;
//!      let from_right = brick.x + brick.width - (ball.x - BALL_RADIUS);
//!      let from_top = ball.y + BALL_RADIUS - brick.y;
//!      let from_bottom = brick.y + brick.height - (ball.y - BALL_RADIUS);
//! 2. Find the least of the four. a.min(b) gives the smaller of two
//!    numbers, and you can go on: a.min(b).min(c).
//! 3. If it's from_left, send the ball back left: make vx negative, with
//!    abs as in step 3. If it's from_right, send it right. If it's
//!    from_top, send it up: make vy negative. Otherwise send it down.
//! ```
//!
//! Right now the ball goes on as it was, so it ploughs through the wall and
//! breaks every brick in its way.

use bricks::model::{BALL_RADIUS, Ball, Rect};

pub fn bounce_off_brick(ball: Ball, brick: Rect) -> Ball {
    // TODO: send the ball back out.
    ball
}
