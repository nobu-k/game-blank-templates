//! The game put together from the finished functions, without a window.

use bricks::SOLUTION as RULES;
use bricks::game::{build_wall, speed_for};
use bricks::model::{BALL_RADIUS, Ball, Brick, GameState, HEIGHT, LIVES, PADDLE_SPEED, PADDLE_WIDTH, PADDLE_Y, Rect, Serve, Status, WIDTH};
use bricks::state::{advance, aim, launch, new_game, paddle_rect, pause, resting_ball, start_game, steer, toggle_pause};

fn brick(x: f64, y: f64, row: u32) -> Brick {
    Brick { row, x, y, width: 44.0, height: 18.0 }
}

/// A game with the ball in flight, nothing else in the way unless asked.
fn playing() -> GameState {
    GameState { bricks: vec![brick(2.0, 40.0, 0)], status: Status::Playing, ..start_game(&RULES, 0) }
}

/// Runs the game for seconds, a frame of a sixtieth at a time.
fn run(mut state: GameState, seconds: f64) -> GameState {
    for _ in 0..(seconds * 60.0).round() as usize {
        state = advance(&RULES, &state, 1.0 / 60.0);
    }
    state
}

fn flying(x: f64, y: f64, vx: f64, vy: f64) -> Ball {
    Ball { x, y, vx, vy }
}

fn close(a: f64, b: f64) -> bool {
    (a - b).abs() < 1e-6
}

#[test]
fn a_game_starts_with_the_ball_on_the_paddle_in_front_of_a_whole_wall() {
    let state = start_game(&RULES, 12);
    assert_eq!(state.status, Status::Serve);
    assert_eq!(state.best, 12);
    assert_eq!(state.lives, LIVES);
    assert_eq!(state.level, 1);
    assert_eq!(state.bricks, build_wall());
    assert_eq!(state.ball, resting_ball(WIDTH / 2.0));
    assert_eq!(state.ball.y + BALL_RADIUS, PADDLE_Y);
}

#[test]
fn launch_sends_the_ball_up_toward_the_middle_at_the_speed_of_the_level() {
    for (paddle, side) in [(100.0, 1.0), (400.0, -1.0)] {
        let launched = launch(&RULES, &aim(&RULES, &start_game(&RULES, 0), paddle));
        assert_eq!(launched.status, Status::Playing);
        assert_eq!(launched.ball.vx.signum(), side);
        assert!(launched.ball.vy < 0.0);
        assert!(close(launched.ball.vx.hypot(launched.ball.vy), speed_for(1)));
    }
    let state = playing();
    assert_eq!(launch(&RULES, &state), state, "launch does nothing unless a ball waits");
}

#[test]
fn aim_moves_the_paddle_and_a_waiting_ball_with_it_and_keeps_it_on_the_field() {
    let state = aim(&RULES, &start_game(&RULES, 0), 100.0);
    assert_eq!(state.paddle, 100.0);
    assert_eq!(state.ball, resting_ball(100.0));
    assert_eq!(aim(&RULES, &start_game(&RULES, 0), -50.0).paddle, PADDLE_WIDTH / 2.0);
    assert_eq!(aim(&RULES, &start_game(&RULES, 0), WIDTH + 50.0).paddle, WIDTH - PADDLE_WIDTH / 2.0);
    for status in [Status::Paused, Status::Over] {
        let state = GameState { status, ..playing() };
        assert_eq!(aim(&RULES, &state, 100.0), state, "the pointer does nothing while {status:?}");
    }
}

#[test]
fn the_keys_move_the_paddle_as_time_passes() {
    let moved = advance(&RULES, &steer(&start_game(&RULES, 0), 1), 0.05);
    assert!(close(moved.paddle, WIDTH / 2.0 + PADDLE_SPEED * 0.05));
    assert_eq!(moved.ball.x, moved.paddle);
    assert_eq!(moved.status, Status::Serve);
}

#[test]
fn advance_does_nothing_while_paused_or_over_or_while_a_ball_waits_untouched() {
    for state in [GameState { status: Status::Paused, ..playing() }, GameState { status: Status::Over, ..playing() }, start_game(&RULES, 0)] {
        assert_eq!(advance(&RULES, &state, 0.05), state);
    }
}

#[test]
fn the_ball_bounces_off_the_walls_and_off_the_paddle_at_an_angle() {
    let state = run(GameState { ball: flying(20.0, 200.0, -300.0, 0.0), ..playing() }, 0.1);
    assert_eq!(state.ball.vx, 300.0);
    assert!(state.ball.x > BALL_RADIUS);
    let state = run(GameState { paddle: 240.0, ball: flying(258.0, 280.0, 0.0, 300.0), ..playing() }, 0.25);
    assert!(state.ball.vy < 0.0);
    assert!(state.ball.vx > 0.0);
    assert_eq!(state.lives, LIVES);
}

#[test]
fn a_brick_breaks_scores_and_bounces_the_ball_back() {
    let state = run(
        GameState { bricks: vec![brick(100.0, 40.0, 0), brick(300.0, 40.0, 4)], ball: flying(122.0, 100.0, 0.0, -300.0), ..playing() },
        0.25,
    );
    assert_eq!(state.bricks, vec![brick(300.0, 40.0, 4)]);
    assert_eq!(state.score, 50);
    assert_eq!(state.hits, 1);
    assert_eq!(state.broken, vec![brick(100.0, 40.0, 0)]);
    assert_eq!(state.ball.vy, 300.0);
}

#[test]
fn a_fast_ball_does_not_go_through_a_brick_in_a_long_frame() {
    let state = advance(
        &RULES,
        &GameState { bricks: vec![brick(100.0, 100.0, 0), brick(300.0, 40.0, 0)], ball: flying(122.0, 140.0, 0.0, -450.0), ..playing() },
        0.1,
    );
    assert_eq!(state.bricks.len(), 1);
    assert_eq!(state.ball.vy, 450.0);
    assert!(state.ball.y > 100.0 + 18.0);
}

#[test]
fn a_missed_ball_takes_a_life_and_the_last_one_ends_the_game() {
    let state = advance(&RULES, &GameState { paddle: 60.0, ball: flying(400.0, HEIGHT, 0.0, 300.0), ..playing() }, 0.1);
    assert_eq!(state.lives, LIVES - 1);
    assert_eq!(state.status, Status::Serve);
    assert_eq!(state.serve, Serve::Missed);
    assert_eq!(state.ball, resting_ball(60.0));

    let miss = |score: u32| advance(&RULES, &GameState { lives: 1, score, best: 100, ball: flying(400.0, HEIGHT, 0.0, 300.0), ..playing() }, 0.1);
    let low = miss(40);
    assert_eq!((low.status, low.lives, low.best, low.is_record), (Status::Over, 0, 100, false));
    let high = miss(140);
    assert_eq!((high.status, high.best, high.is_record), (Status::Over, 140, true));
}

#[test]
fn the_last_brick_starts_the_next_level_with_a_faster_ball() {
    let state = run(GameState { paddle: 300.0, bricks: vec![brick(100.0, 40.0, 0)], ball: flying(122.0, 100.0, 0.0, -300.0), ..playing() }, 0.25);
    assert_eq!(state.level, 2);
    assert_eq!(state.status, Status::Serve);
    assert_eq!(state.serve, Serve::Cleared);
    assert_eq!(state.bricks, build_wall());
    assert_eq!(state.ball, resting_ball(300.0));
    let ball = launch(&RULES, &state).ball;
    assert!(close(ball.vx.hypot(ball.vy), speed_for(2)));
    assert!(speed_for(2) > speed_for(1));
}

#[test]
fn a_perfect_paddle_clears_a_whole_wall() {
    let mut state = launch(&RULES, &start_game(&RULES, 0));
    let mut frame = 0;
    while frame < 60 * 600 && state.level == 1 {
        // Keep the paddle under the ball, a little to one side to vary the angle.
        let side = if (frame >> 7) % 2 == 1 { 12.0 } else { -12.0 };
        state = aim(&RULES, &state, state.ball.x + side);
        state = advance(&RULES, &state, 1.0 / 60.0);
        if state.status == Status::Serve {
            state = launch(&RULES, &state);
        }
        frame += 1;
    }
    assert_eq!(state.level, 2);
    assert_eq!(state.lives, LIVES);
    assert_eq!(state.score, 10 * (10 + 20 + 30 + 40 + 50));
}

#[test]
fn one_key_launches_pauses_and_goes_on_and_leaving_lets_go_of_the_keys() {
    let mut state = toggle_pause(&RULES, &start_game(&RULES, 0));
    assert_eq!(state.status, Status::Playing);
    state = toggle_pause(&RULES, &state);
    assert_eq!(state.status, Status::Paused);
    assert_eq!(toggle_pause(&RULES, &state).status, Status::Playing);
    let over = GameState { status: Status::Over, ..playing() };
    assert_eq!(toggle_pause(&RULES, &over), over);
    let left = pause(&GameState { steer: -1, ..playing() });
    assert_eq!((left.status, left.steer), (Status::Paused, 0));
}

#[test]
fn a_new_game_keeps_the_best_score() {
    let over = GameState { status: Status::Over, score: 90, best: 300, level: 3, ..playing() };
    assert_eq!(new_game(&RULES, &over), start_game(&RULES, 300));
    assert_eq!(paddle_rect(100.0), Rect { x: 100.0 - PADDLE_WIDTH / 2.0, y: PADDLE_Y, width: PADDLE_WIDTH, height: 10.0 });
}

#[test]
fn an_index_that_is_not_in_the_list_breaks_nothing() {
    fn far(_: Ball, _: &[Brick]) -> Option<usize> {
        Some(99)
    }
    let rules = bricks::Rules { hit_brick: far, ..RULES };
    let state = GameState { ball: flying(24.0, 63.0, 0.0, -300.0), bricks: vec![brick(2.0, 40.0, 0), brick(300.0, 40.0, 0)], ..playing() };
    assert_eq!(advance(&rules, &state, 0.05).bricks, state.bricks);
}
