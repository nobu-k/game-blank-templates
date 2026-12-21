//! Step 6: aim with the paddle
//!
//! Where the ball lands on the paddle sets where it goes next. In the middle,
//! it goes straight up. Toward an end, it goes off more to that side, up to
//! MAX_ANGLE, which is 60 degrees from straight up, at the very end:
//!
//! ```text
//!    \ 60°          |          60° /
//!      \            |            /
//!        (=========================)
//!      -1    -0.5    0     0.5     1     offset
//! ```
//!
//! The ball keeps its speed: only its direction changes. This is the biggest
//! step, so take your time. One way to do it:
//!
//! ```text
//! 1. If the ball doesn't touch the paddle, return it as it is. Your
//!    overlaps tells you.
//! 2. Find the middle of the paddle: paddle.x + paddle.width / 2.0
//! 3. Find the offset: how far the ball's middle is right of the paddle's
//!    middle, divided by half the paddle's width. It's -1 at the left end,
//!    0 in the middle and 1 at the right end.
//! 4. The angle is offset * MAX_ANGLE.
//! 5. The speed is (ball.vx * ball.vx + ball.vy * ball.vy).sqrt()
//! 6. Return the ball with vx: speed * angle.sin() and
//!    vy: -speed * angle.cos(). sin and cos split the speed into how much
//!    goes sideways and how much goes up. vy is negative because the ball
//!    goes up.
//! ```
//!
//! Right now the ball bounces straight back, like a ball off a mirror,
//! wherever it lands, so you can't aim.

use bricks::model::{Ball, MAX_ANGLE, Rect};

use crate::step05_overlaps::overlaps;

pub fn bounce_off_paddle(ball: Ball, paddle: Rect) -> Ball {
    // TODO: send the ball off at an angle.
    if overlaps(ball, paddle) {
        return Ball { vy: -ball.vy.abs(), ..ball };
    }
    ball
}
