//! Step 3: bounce off the walls
//!
//! The ball is BALL_RADIUS (6.0) units from its middle to its edge. It
//! touches the left wall when its left edge, `ball.x - BALL_RADIUS`, is less
//! than 0. Then it has to go right: `vx` has to be positive. It goes on up or
//! down as before.
//!
//! ```text
//! |\
//! | \     Off the left wall, vx: -150.0 becomes vx: 150.0,
//! | /     and vy stays as it is.
//! |/
//! ```
//!
//! In the same way, the ball touches the right wall when its right edge,
//! `ball.x + BALL_RADIUS`, is more than `width`. Then `vx` has to be
//! negative. At the top, where `ball.y - BALL_RADIUS` is less than 0, `vy`
//! has to be positive, so the ball goes down. The bottom is open: that's where
//! you can miss the ball.
//!
//! Why not turn the ball with `-vx`? On the next move after a bounce, the
//! ball can still be a little past the wall, and turning it again would send
//! it back in. `vx.abs()` is `vx` without its minus sign, so it's always
//! positive, and `-vx.abs()` is always negative.
//!
//! Right now the ball flies through the walls and off the field. Return a new
//! ball, such as `Ball { vx: 150.0, ..ball }`: a copy of `ball` with
//! another `vx`.

use bricks::model::{BALL_RADIUS, Ball};

pub fn bounce_off_walls(ball: Ball, width: f64) -> Ball {
    // TODO: bounce off the left wall, the right wall and the top.
    ball
}
