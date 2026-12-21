//! Plays the game through its window, without showing it, on the finished functions.

use bricks::model::{Ball, GameState, LIVES, PADDLE_SPEED, PADDLE_WIDTH, Status, WIDTH};
use bricks::{App, SOLUTION};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, pos2, vec2};

type Test = Harness<'static, Window<App>>;

fn harness() -> Test {
    kit::storage::use_memory();
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    })
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn press(harness: &mut Test, pos: Pos2, pressed: bool) {
    harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    harness.run_steps(1);
}

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    press(harness, pos, true);
    press(harness, pos, false);
}

/// Seconds of play, one frame at a time.
fn play(harness: &mut Test, seconds: f32) {
    harness.run_steps((seconds * 60.0) as usize);
}

#[test]
fn the_mouse_aims_the_paddle_and_a_click_launches() {
    let mut harness = harness();
    harness.run_steps(2);
    let board = app(&harness).board_rect();
    harness.hover_at(pos2(board.left() + board.width() / 4.0, board.center().y));
    harness.run_steps(1);
    let state = app(&harness).state();
    assert!((state.paddle - WIDTH / 4.0).abs() < 1.0, "the paddle is at {}", state.paddle);
    assert_eq!(state.ball.x, state.paddle, "the ball waits on the paddle");
    click(&mut harness, board.center());
    assert_eq!(app(&harness).state().status, Status::Playing);
    assert!(app(&harness).state().ball.vx > 0.0, "the ball goes toward the middle");
    play(&mut harness, 0.2);
    assert!(app(&harness).state().ball.y < 300.0, "the ball flies up");
}

#[test]
fn the_keys_steer_launch_and_pause() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.key_down(Key::A);
    play(&mut harness, 0.5);
    harness.key_up(Key::A);
    harness.run_steps(1);
    let paddle = app(&harness).state().paddle;
    assert!(paddle < WIDTH / 2.0 - PADDLE_SPEED * 0.3, "A pushes the paddle left: it is at {paddle}");
    harness.run_steps(10);
    assert_eq!(app(&harness).state().paddle, paddle, "and stops when let go");
    harness.key_down(Key::ArrowRight);
    play(&mut harness, 2.0);
    harness.key_up(Key::ArrowRight);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().paddle, WIDTH - PADDLE_WIDTH / 2.0, "the right arrow pushes it to the wall");

    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().status, Status::Playing);
    assert!(app(&harness).state().ball.vx < 0.0, "launched toward the middle");
    harness.key_press(Key::P);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().status, Status::Paused);
    assert_eq!(harness.get_all_by_label("Resume").count(), 2, "the pause panel has its own Resume button");
    harness.get_all_by_label("Resume").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Playing);
    harness.get_by_label("Pause").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Paused);
}

#[test]
fn three_missed_balls_end_the_game_and_enter_starts_again() {
    let mut harness = harness();
    harness.run_steps(2);
    for _ in 0..LIVES {
        // The ball falls past a paddle at the far side.
        let state = GameState {
            status: Status::Playing,
            paddle: WIDTH - PADDLE_WIDTH / 2.0,
            ball: Ball { x: 60.0, y: 300.0, vx: 0.0, vy: 300.0 },
            ..app(&harness).state().clone()
        };
        harness.state_mut().0.set_state(state);
        play(&mut harness, 0.5);
    }
    assert_eq!(app(&harness).state().status, Status::Over);
    play(&mut harness, 0.6);
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Serve);
    assert_eq!(app(&harness).state().lives, LIVES);
}

#[test]
fn up_launches_and_the_ball_breaks_bricks() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.key_press(Key::ArrowUp);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().status, Status::Playing);
    play(&mut harness, 1.5);
    assert!(app(&harness).state().score > 0, "a brick broke");
    assert!(app(&harness).state().bricks.len() < 50);
}
