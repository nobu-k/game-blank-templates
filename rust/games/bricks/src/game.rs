//! The logic of Bricks as small functions, in the order in which the exercises
//! in learn/bricks build them up. Each is the solution to one exercise.

use crate::model::{
    BALL_RADIUS, BRICK_COLS, BRICK_GAP, BRICK_HEIGHT, BRICK_ROWS, BRICK_WIDTH, Ball, Brick, MAX_ANGLE, PADDLE_WIDTH, Rect,
    WALL_LEFT, WALL_TOP,
};

/// Where the middle of the paddle goes when the player points at target: as
/// close to it as it can be with the whole paddle on a field width wide.
pub fn paddle_x(target: f64, width: f64) -> f64 {
    let half = PADDLE_WIDTH / 2.0;
    target.max(half).min(width - half)
}

/// The ball seconds later, gone on in a straight line.
pub fn move_ball(ball: Ball, seconds: f64) -> Ball {
    Ball { x: ball.x + ball.vx * seconds, y: ball.y + ball.vy * seconds, ..ball }
}

/// The ball turned back into a field width wide where it touches the left
/// wall, the right wall or the top. The bottom is open.
pub fn bounce_off_walls(ball: Ball, width: f64) -> Ball {
    let mut vx = ball.vx;
    let mut vy = ball.vy;
    if ball.x - BALL_RADIUS < 0.0 {
        vx = vx.abs();
    }
    if ball.x + BALL_RADIUS > width {
        vx = -vx.abs();
    }
    if ball.y - BALL_RADIUS < 0.0 {
        vy = vy.abs();
    }
    Ball { vx, vy, ..ball }
}

/// Whether all of the ball has dropped below a field height high.
pub fn ball_lost(ball: Ball, height: f64) -> bool {
    ball.y - BALL_RADIUS > height
}

/// Whether the ball, taken as the square around it, touches rect.
pub fn overlaps(ball: Ball, rect: Rect) -> bool {
    ball.x + BALL_RADIUS > rect.x
        && ball.x - BALL_RADIUS < rect.x + rect.width
        && ball.y + BALL_RADIUS > rect.y
        && ball.y - BALL_RADIUS < rect.y + rect.height
}

/// The ball after it meets the paddle: going up again, at the same speed, at
/// an angle set by where it lands. Straight up in the middle, and MAX_ANGLE to
/// the side at the ends. A ball that doesn't touch the paddle goes on as it is.
pub fn bounce_off_paddle(ball: Ball, paddle: Rect) -> Ball {
    if !overlaps(ball, paddle) {
        return ball;
    }
    let middle = paddle.x + paddle.width / 2.0;
    let offset = (ball.x - middle) / (paddle.width / 2.0);
    let angle = offset * MAX_ANGLE;
    let speed = (ball.vx * ball.vx + ball.vy * ball.vy).sqrt();
    Ball { vx: speed * angle.sin(), vy: -speed * angle.cos(), ..ball }
}

/// The index of the first brick in bricks the ball touches, or None.
pub fn hit_brick(ball: Ball, bricks: &[Brick]) -> Option<usize> {
    bricks.iter().position(|brick| overlaps(ball, brick.rect()))
}

/// The ball after it hits brick: sent back out of the side it went in
/// through, which is the side it is least far in from.
pub fn bounce_off_brick(ball: Ball, brick: Rect) -> Ball {
    let from_left = ball.x + BALL_RADIUS - brick.x;
    let from_right = brick.x + brick.width - (ball.x - BALL_RADIUS);
    let from_top = ball.y + BALL_RADIUS - brick.y;
    let from_bottom = brick.y + brick.height - (ball.y - BALL_RADIUS);
    let least = from_left.min(from_right).min(from_top).min(from_bottom);
    if least == from_left {
        Ball { vx: -ball.vx.abs(), ..ball }
    } else if least == from_right {
        Ball { vx: ball.vx.abs(), ..ball }
    } else if least == from_top {
        Ball { vy: -ball.vy.abs(), ..ball }
    } else {
        Ball { vy: ball.vy.abs(), ..ball }
    }
}

/// The points for a brick in row: 10 in the bottom row, 10 more each row up.
pub fn brick_points(row: u32) -> u32 {
    (BRICK_ROWS - row) * 10
}

/// The bricks a level starts with: BRICK_ROWS rows of BRICK_COLS, row by row
/// from the top, and each row from left to right.
pub fn build_wall() -> Vec<Brick> {
    let mut bricks = Vec::new();
    for row in 0..BRICK_ROWS {
        for col in 0..BRICK_COLS {
            bricks.push(Brick {
                row,
                x: WALL_LEFT + col as f64 * (BRICK_WIDTH + BRICK_GAP),
                y: WALL_TOP + row as f64 * (BRICK_HEIGHT + BRICK_GAP),
                width: BRICK_WIDTH,
                height: BRICK_HEIGHT,
            });
        }
    }
    bricks
}

/// How fast the ball goes on level, in units a second.
pub fn speed_for(level: u32) -> f64 {
    (240.0 + level as f64 * 30.0).min(450.0)
}
