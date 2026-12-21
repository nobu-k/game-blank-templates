//! Your Bricks functions, one file per step. Open them in order:
//! src/step01_paddle_x.rs first. The guide beside the game says which one is
//! next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_paddle_x;
pub mod step02_move_ball;
pub mod step03_bounce_off_walls;
pub mod step04_ball_lost;
pub mod step05_overlaps;
pub mod step06_bounce_off_paddle;
pub mod step07_hit_brick;
pub mod step08_bounce_off_brick;
pub mod step09_brick_points;
pub mod step10_build_wall;
pub mod step11_speed_for;

/// The game runs on these: your functions.
pub const RULES: bricks::Rules = bricks::Rules {
    paddle_x: step01_paddle_x::paddle_x,
    move_ball: step02_move_ball::move_ball,
    bounce_off_walls: step03_bounce_off_walls::bounce_off_walls,
    ball_lost: step04_ball_lost::ball_lost,
    overlaps: step05_overlaps::overlaps,
    bounce_off_paddle: step06_bounce_off_paddle::bounce_off_paddle,
    hit_brick: step07_hit_brick::hit_brick,
    bounce_off_brick: step08_bounce_off_brick::bounce_off_brick,
    brick_points: step09_brick_points::brick_points,
    build_wall: step10_build_wall::build_wall,
    speed_for: step11_speed_for::speed_for,
};
