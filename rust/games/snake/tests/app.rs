//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use snake::model::{Cell, Direction, Ending, GameState, Status};
use snake::{App, SOLUTION};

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
fn an_arrow_key_starts_the_snake_and_it_runs_into_the_wall() {
    let mut harness = harness();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Ready);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().status, Status::Playing);
    play(&mut harness, 1.0);
    assert!(app(&harness).state().snake[0].col > 5, "the snake moves right");
    // Put the food out of the way, so the snake goes straight into the wall.
    let state = GameState { food: Some(Cell { col: 0, row: 0 }), ..app(&harness).state().clone() };
    harness.state_mut().0.set_state(state);
    play(&mut harness, 5.0);
    assert_eq!(app(&harness).state().status, Status::Over);
    assert_eq!(app(&harness).state().ending, Some(Ending::Wall));
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Ready);
    assert_eq!(app(&harness).state().round, 1);
}

#[test]
fn w_a_s_d_steer_and_p_pauses() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.key_press(Key::W);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().turns, vec![Direction::Up]);
    harness.key_press(Key::A);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().turns, vec![Direction::Up, Direction::Left]);
    harness.key_press(Key::P);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().status, Status::Paused);
    assert_eq!(harness.get_all_by_label("Resume").count(), 2, "the pause panel has its own Resume button");
    harness.get_all_by_label("Resume").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Playing);
    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().status, Status::Paused);
}

#[test]
fn a_click_on_the_board_starts_and_a_drag_steers() {
    let mut harness = harness();
    harness.run_steps(2);
    let board = app(&harness).board_rect();
    let center = board.center();
    click(&mut harness, center);
    assert_eq!(app(&harness).state().status, Status::Playing);
    harness.hover_at(center);
    harness.run_steps(1);
    press(&mut harness, center, true);
    for step in 1..=8 {
        harness.hover_at(center + vec2(0.0, -6.0 * step as f32));
        harness.run_steps(1);
    }
    press(&mut harness, center + vec2(0.0, -48.0), false);
    assert_eq!(app(&harness).state().turns.first(), Some(&Direction::Up));
    assert_eq!(app(&harness).state().status, Status::Playing, "a drag isn't a click");
}

#[test]
fn the_pause_button_pauses_and_new_game_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Start").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Playing);
    harness.get_by_label("Pause").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Paused);
    harness.get_all_by_label("New game").next().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Ready);
}
