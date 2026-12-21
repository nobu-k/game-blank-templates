//! Plays the game through its window, without showing it, on the finished functions.

use blocks::model::{GameState, Status};
use blocks::pictures::Action;
use blocks::{App, SOLUTION};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

type Test = Harness<'static, Window<App>>;

fn harness() -> Test {
    kit::storage::use_memory();
    Harness::builder()
        .with_size(vec2(1040.0, 760.0))
        .with_step_dt(1.0 / 60.0)
        .build_eframe(|cc| {
            kit::ui::setup(&cc.egui_ctx);
            Window(App::new(SOLUTION))
        })
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn status(harness: &Test) -> Status {
    app(harness).state().status
}

fn key(harness: &mut Test, key: Key, pressed: bool, repeat: bool) {
    harness.event(Event::Key {
        key,
        physical_key: Some(key),
        pressed,
        repeat,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(1);
}

fn press(harness: &mut Test, pos: Pos2, pressed: bool) {
    harness.event(Event::PointerButton {
        pos,
        button: PointerButton::Primary,
        pressed,
        modifiers: Modifiers::NONE,
    });
    harness.run_steps(1);
}

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    press(harness, pos, true);
    press(harness, pos, false);
}

fn col(harness: &Test) -> i32 {
    app(harness).state().piece.unwrap().col
}

#[test]
fn a_click_on_the_well_starts_and_the_keys_move_turn_and_drop() {
    let mut harness = harness();
    harness.run_steps(2);
    assert_eq!(status(&harness), Status::Ready);
    let center = app(&harness).frame_rect().center();
    click(&mut harness, center);
    assert_eq!(status(&harness), Status::Playing);

    // Left moves; held down, it repeats.
    let start = col(&harness);
    key(&mut harness, Key::ArrowLeft, true, false);
    key(&mut harness, Key::ArrowLeft, true, true);
    key(&mut harness, Key::ArrowLeft, false, false);
    assert_eq!(col(&harness), start - 2);

    // Up turns, but not again while held down. X turns too.
    let blocks = app(&harness).state().piece.unwrap().blocks;
    key(&mut harness, Key::ArrowUp, true, false);
    let turned = app(&harness).state().piece.unwrap().blocks;
    assert_ne!(turned, blocks);
    key(&mut harness, Key::ArrowUp, true, true);
    key(&mut harness, Key::ArrowUp, false, false);
    assert_eq!(app(&harness).state().piece.unwrap().blocks, turned);
    harness.key_press(Key::X);
    harness.run_steps(1);
    assert_ne!(app(&harness).state().piece.unwrap().blocks, turned);

    // Space drops, and the next piece comes in.
    let next = app(&harness).state().next;
    harness.key_press(Key::Space);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().piece.unwrap().shape, next);
}

#[test]
fn p_pauses_and_the_pause_panel_resumes() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    assert_eq!(status(&harness), Status::Playing);
    harness.key_press(Key::P);
    harness.run_steps(1);
    assert_eq!(status(&harness), Status::Paused);
    // Piece keys do nothing while paused.
    let before = app(&harness).state().clone();
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().piece, before.piece);
    assert_eq!(
        harness.get_all_by_label("Resume").count(),
        2,
        "the pause panel has its own Resume button"
    );
    harness.get_all_by_label("Resume").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(status(&harness), Status::Playing);
    harness.key_press(Key::Escape);
    harness.run_steps(1);
    assert_eq!(status(&harness), Status::Paused);
}

#[test]
fn the_pad_moves_and_repeats_while_held() {
    let mut harness = harness();
    harness.run_steps(2);
    let right = app(&harness).pad_rect(Action::Right).center();
    let start = col(&harness);
    harness.hover_at(right);
    harness.run_steps(1);
    press(&mut harness, right, true);
    assert_eq!(status(&harness), Status::Playing);
    assert_eq!(col(&harness), start + 1);
    harness.run_steps(20);
    assert!(col(&harness) >= start + 2, "held down, it repeats");
    press(&mut harness, right, false);
    let stopped = col(&harness);
    harness.run_steps(20);
    assert_eq!(col(&harness), stopped);
}

#[test]
fn dropping_every_piece_fills_the_well_and_enter_starts_again() {
    let mut harness = harness();
    harness.run_steps(2);
    for _ in 0..300 {
        if status(&harness) == Status::Over {
            break;
        }
        harness.key_press(Key::Space);
        harness.run_steps(2);
    }
    assert_eq!(status(&harness), Status::Over);
    harness.run_steps(40);
    assert_eq!(
        harness.get_all_by_label("New game").count(),
        2,
        "the result panel has its own New game button"
    );
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(status(&harness), Status::Ready);
}

#[test]
fn the_new_game_button_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    let state = GameState {
        score: 300,
        lines: 3,
        status: Status::Playing,
        ..app(&harness).state().clone()
    };
    harness.state_mut().0.set_state(state);
    harness.run_steps(1);
    harness.get_by_label("Pause").click();
    harness.run_steps(2);
    assert_eq!(status(&harness), Status::Paused);
    harness.get_all_by_label("New game").next().unwrap().click();
    harness.run_steps(2);
    assert_eq!(status(&harness), Status::Ready);
    assert_eq!(app(&harness).state().score, 0);
}
