//! Plays the game through its window, without showing it, on the finished functions.

use echo::model::{GameState, Status};
use echo::{App, SOLUTION};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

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

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    for pressed in [true, false] {
        harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
}

fn key(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

/// Seconds of play, one frame at a time.
fn play(harness: &mut Test, seconds: f32) {
    harness.run_steps((seconds * 60.0) as usize);
}

/// Waits for the player's turn.
fn until_my_turn(harness: &mut Test) {
    for _ in 0..600 {
        if app(harness).state().status == Status::Repeating {
            return;
        }
        harness.run_steps(1);
    }
    panic!("the playback never ended: {:?}", app(harness).state());
}

const ARROWS: [Key; 4] = [Key::ArrowUp, Key::ArrowRight, Key::ArrowLeft, Key::ArrowDown];
const DIGITS: [Key; 4] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4];

#[test]
fn keys_and_clicks_play_rounds_until_a_wrong_pad() {
    let mut harness = harness();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Ready);
    // Before Start, a key only plays its pad.
    key(&mut harness, Key::Num3);
    assert_eq!(app(&harness).state().flash.map(|flash| flash.pad), Some(2));
    assert_eq!(app(&harness).state().status, Status::Ready);

    harness.get_by_label("Start").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Showing);
    for round in 1..=3 {
        until_my_turn(&mut harness);
        for pad in app(&harness).state().sequence.clone() {
            match round {
                1 => key(&mut harness, DIGITS[pad]),
                2 => key(&mut harness, ARROWS[pad]),
                _ => {
                    let center = app(&harness).pad_rect(pad).center();
                    click(&mut harness, center);
                }
            }
        }
        assert_eq!(app(&harness).state().score, round);
    }
    until_my_turn(&mut harness);
    let wrong = (app(&harness).state().sequence[0] + 1) % 4;
    key(&mut harness, DIGITS[wrong]);
    assert_eq!(app(&harness).state().status, Status::Over);
    assert_eq!(app(&harness).state().best, 3);
    play(&mut harness, 1.0);
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    key(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().status, Status::Showing);
    assert_eq!(app(&harness).state().score, 0);
    assert_eq!(app(&harness).state().best, 3);
}

#[test]
fn space_and_p_pause_and_the_playback_starts_again() {
    let mut harness = harness();
    harness.run_steps(2);
    key(&mut harness, Key::Space);
    assert_eq!(app(&harness).state().status, Status::Showing);
    play(&mut harness, 0.3);
    key(&mut harness, Key::P);
    assert_eq!(app(&harness).state().status, Status::Paused);
    assert_eq!(harness.get_all_by_label("Resume").count(), 2, "the pause panel has its own Resume button");
    harness.get_all_by_label("Resume").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Showing);
    assert!(app(&harness).state().clock < 0.0, "the playback starts again from its start");
    key(&mut harness, Key::Space);
    assert_eq!(app(&harness).state().status, Status::Paused);
    harness.get_all_by_label("New game").next().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Showing);
}

#[test]
fn clicks_during_the_playback_do_nothing() {
    let mut harness = harness();
    harness.run_steps(2);
    let state = GameState { sequence: vec![0, 1, 2], status: Status::Showing, clock: 0.0, ..app(&harness).state().clone() };
    harness.state_mut().0.set_state(state);
    harness.run_steps(1);
    let center = app(&harness).pad_rect(3).center();
    click(&mut harness, center);
    assert!(app(&harness).state().presses.is_empty());
    assert_eq!(app(&harness).state().press_count, 0);
}
