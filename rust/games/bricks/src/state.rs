//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the
//! table of step functions.

use std::f64::consts::PI;

use crate::Rules;
use crate::model::{
    BALL_RADIUS, Ball, GameState, HEIGHT, LIVES, PADDLE_HEIGHT, PADDLE_SPEED, PADDLE_WIDTH, PADDLE_Y, Rect, Serve, Status, WIDTH,
};

/// How far from straight up a launched ball goes: 30 degrees.
pub const LAUNCH_ANGLE: f64 = PI / 6.0;

/// The ball moves this many seconds at a time, which at its top speed is less
/// than a unit, so it can't jump over a brick or the paddle in a long frame.
pub const SUB_STEP: f64 = 1.0 / 480.0;

/// A longer frame counts as this many seconds, as after a pause.
pub const MAX_SECONDS: f64 = 0.1;

/// How many broken bricks the game keeps, to show them bursting.
pub const MAX_BROKEN: usize = 6;

/// The paddle, with its middle at paddle.
pub fn paddle_rect(paddle: f64) -> Rect {
    Rect { x: paddle - PADDLE_WIDTH / 2.0, y: PADDLE_Y, width: PADDLE_WIDTH, height: PADDLE_HEIGHT }
}

/// A ball that sits still on top of the paddle.
pub fn resting_ball(paddle: f64) -> Ball {
    Ball { x: paddle, y: PADDLE_Y - BALL_RADIUS, vx: 0.0, vy: 0.0 }
}

/// Which way a ball launched from paddle goes: toward the middle, 1 right and -1 left.
pub fn launch_side(paddle: f64) -> f64 {
    if paddle <= WIDTH / 2.0 { 1.0 } else { -1.0 }
}

pub fn start_game(rules: &Rules, best: u32) -> GameState {
    let paddle = WIDTH / 2.0;
    GameState {
        ball: resting_ball(paddle),
        paddle,
        steer: 0,
        bricks: (rules.build_wall)(),
        broken: Vec::new(),
        hits: 0,
        lives: LIVES,
        level: 1,
        score: 0,
        best,
        status: Status::Serve,
        serve: Serve::Start,
        is_record: false,
    }
}

/// Sends a waiting ball up, at the speed of the level.
pub fn launch(rules: &Rules, state: &GameState) -> GameState {
    if state.status != Status::Serve {
        return state.clone();
    }
    let speed = (rules.speed_for)(state.level);
    let ball = Ball {
        vx: launch_side(state.paddle) * speed * LAUNCH_ANGLE.sin(),
        vy: -speed * LAUNCH_ANGLE.cos(),
        ..state.ball
    };
    GameState { ball, status: Status::Playing, ..state.clone() }
}

/// Moves the paddle as close to target as it goes. A waiting ball comes along.
fn move_paddle(rules: &Rules, state: GameState, target: f64) -> GameState {
    let paddle = (rules.paddle_x)(target, WIDTH);
    if paddle == state.paddle {
        return state;
    }
    let ball = if state.status == Status::Serve { resting_ball(paddle) } else { state.ball };
    GameState { paddle, ball, ..state }
}

/// The paddle goes where the player points, unless the game stands still.
pub fn aim(rules: &Rules, state: &GameState, x: f64) -> GameState {
    if !matches!(state.status, Status::Serve | Status::Playing) {
        return state.clone();
    }
    move_paddle(rules, state.clone(), x)
}

/// The keys held down push the paddle this way, from now on: -1 left, 0 not
/// at all, 1 right.
pub fn steer(state: &GameState, steer: i8) -> GameState {
    GameState { steer, ..state.clone() }
}

fn end_game(state: GameState) -> GameState {
    let is_record = state.score > state.best;
    let best = if is_record { state.score } else { state.best };
    GameState { status: Status::Over, is_record, best, ..state }
}

/// The game seconds later. The keys move the paddle, and the ball moves in
/// small steps, bouncing and breaking bricks on the way.
pub fn advance(rules: &Rules, state: &GameState, seconds: f64) -> GameState {
    if !matches!(state.status, Status::Serve | Status::Playing) {
        return state.clone();
    }
    let time = seconds.min(MAX_SECONDS);
    let steered = if state.steer == 0 {
        state.clone()
    } else {
        move_paddle(rules, state.clone(), state.paddle + f64::from(state.steer) * PADDLE_SPEED * time)
    };
    if steered.status != Status::Playing || time <= 0.0 {
        return steered;
    }

    let paddle = paddle_rect(steered.paddle);
    let mut ball = steered.ball;
    let mut bricks = steered.bricks.clone();
    let mut broken = steered.broken.clone();
    let mut hits = steered.hits;
    let mut score = steered.score;
    let count = (time / SUB_STEP).ceil() as usize;
    for _ in 0..count {
        ball = (rules.move_ball)(ball, time / count as f64);
        ball = (rules.bounce_off_walls)(ball, WIDTH);
        ball = (rules.bounce_off_paddle)(ball, paddle);

        // An index the learner's code made up breaks nothing.
        if let Some(index) = (rules.hit_brick)(ball, &bricks).filter(|&index| index < bricks.len()) {
            let brick = bricks.remove(index);
            ball = (rules.bounce_off_brick)(ball, brick.rect());
            broken.drain(..broken.len().saturating_sub(MAX_BROKEN - 1));
            broken.push(brick);
            hits += 1;
            score += (rules.brick_points)(brick.row);
            if bricks.is_empty() {
                return GameState {
                    ball: resting_ball(steered.paddle),
                    bricks: (rules.build_wall)(),
                    broken,
                    hits,
                    score,
                    level: steered.level + 1,
                    status: Status::Serve,
                    serve: Serve::Cleared,
                    ..steered
                };
            }
        }

        if (rules.ball_lost)(ball, HEIGHT) {
            let lost = GameState { ball, bricks, broken, hits, score, ..steered.clone() };
            if steered.lives <= 1 {
                return end_game(GameState { lives: 0, ..lost });
            }
            return GameState {
                ball: resting_ball(steered.paddle),
                lives: steered.lives - 1,
                status: Status::Serve,
                serve: Serve::Missed,
                ..lost
            };
        }
    }
    GameState { ball, bricks, broken, hits, score, ..steered }
}

/// Launches a waiting ball, pauses a moving one, or goes on after a pause.
pub fn toggle_pause(rules: &Rules, state: &GameState) -> GameState {
    match state.status {
        Status::Serve => launch(rules, state),
        Status::Playing => GameState { status: Status::Paused, ..state.clone() },
        Status::Paused => GameState { status: Status::Playing, ..state.clone() },
        Status::Over => state.clone(),
    }
}

/// Pauses a moving ball and lets go of the keys, for when the window goes out of sight.
pub fn pause(state: &GameState) -> GameState {
    let status = if state.status == Status::Playing { Status::Paused } else { state.status };
    GameState { status, steer: 0, ..state.clone() }
}

pub fn new_game(rules: &Rules, state: &GameState) -> GameState {
    start_game(rules, state.best)
}
