//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use towers::model::Ending;
use towers::{App, SOLUTION, game};

type Test = Harness<'static, Window<App>>;

fn harness_with_step(step: f32) -> Test {
    kit::storage::use_memory();
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(step).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    })
}

fn harness() -> Test {
    harness_with_step(1.0 / 60.0)
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn button(harness: &mut Test, pos: Pos2, pressed: bool) {
    harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    harness.run_steps(1);
}

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    button(harness, pos, true);
    button(harness, pos, false);
}

fn click_peg(harness: &mut Test, peg: usize) {
    let pos = app(harness).peg_point(peg);
    click(harness, pos);
}

fn press(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

#[test]
fn a_whole_game_with_clicks_ends_with_the_result_and_play_again() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("3").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().size, 3);
    for step in game::solve(3, 0, 2) {
        click_peg(&mut harness, step.from);
        assert_eq!(app(&harness).state().lifted, Some(step.from));
        click_peg(&mut harness, step.to);
    }
    assert!(app(&harness).is_over());
    assert_eq!(app(&harness).state().moves, 7);
    assert!(app(&harness).state().is_record);
    assert_eq!(kit::storage::get("towers.best.3"), Some(7));
    assert_eq!(kit::storage::get("towers.size"), Some(3));
    harness.run_steps(60);
    assert!(app(&harness).result_shown());
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().moves, 0);
    assert_eq!(app(&harness).state().best.get(&3), Some(&7));
}

#[test]
fn keys_lift_and_drop_discs_and_escape_puts_one_back() {
    let mut harness = harness();
    harness.run_steps(2);
    press(&mut harness, Key::Num1);
    assert_eq!(app(&harness).state().lifted, Some(0));
    press(&mut harness, Key::Escape);
    assert_eq!(app(&harness).state().lifted, None);
    press(&mut harness, Key::Num1);
    press(&mut harness, Key::Num3);
    assert_eq!(format!("{:?}", app(&harness).state().pegs), "[[4, 3, 2], [], [1]]");
}

#[test]
fn a_disc_can_be_dragged_to_another_peg_and_falls_back_from_a_smaller_one() {
    let mut harness = harness();
    harness.run_steps(30);
    let (from, to) = (app(&harness).peg_point(0), app(&harness).peg_point(1));
    harness.hover_at(from);
    harness.run_steps(1);
    button(&mut harness, from, true);
    for step in 1..=10 {
        harness.hover_at(from + (to - from) * step as f32 / 10.0);
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().lifted, Some(0));
    button(&mut harness, to, false);
    harness.run_steps(2);
    assert_eq!(format!("{:?}", app(&harness).state().pegs), "[[4, 3, 2], [1], []]");

    harness.hover_at(from);
    harness.run_steps(1);
    button(&mut harness, from, true);
    for step in 1..=10 {
        harness.hover_at(from + (to - from) * step as f32 / 10.0);
        harness.run_steps(1);
    }
    button(&mut harness, to, false);
    harness.run_steps(2);
    assert_eq!(format!("{:?}", app(&harness).state().pegs), "[[4, 3, 2], [1], []]");
    assert_eq!(app(&harness).state().lifted, None);
}

#[test]
fn watch_plays_seven_discs_to_the_end_with_pause_and_stop() {
    let mut harness = harness_with_step(0.1);
    harness.run_steps(2);
    harness.get_by_label("7").click();
    harness.run_steps(2);
    harness.get_by_label("Watch").click();
    harness.run_steps(60);
    assert!(app(&harness).is_watching());
    press(&mut harness, Key::P);
    let done = app(&harness).state().watch.as_ref().unwrap().done;
    assert!(done > 0);
    harness.run_steps(20);
    assert_eq!(app(&harness).state().watch.as_ref().unwrap().done, done);
    harness.get_by_label("Resume").click();
    harness.run_steps(400);
    let state = app(&harness).state();
    assert_eq!(state.watch.as_ref().unwrap().ending, Some(Ending::Solved));
    assert_eq!(state.moves, 127);
    assert!(state.best.is_empty());
    assert!(app(&harness).result_shown());
    harness.get_by_label("Your turn").click();
    harness.run_steps(2);
    assert!(app(&harness).state().watch.is_none());
    assert_eq!(app(&harness).state().pegs[0].len(), 7);
    harness.get_by_label("Watch").click();
    harness.run_steps(5);
    harness.get_by_label("Stop").click();
    harness.run_steps(2);
    assert!(app(&harness).state().watch.is_none());
}

#[test]
fn leaving_the_window_pauses_watch() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Watch").click();
    harness.run_steps(5);
    harness.input_mut().focused = false;
    harness.event(Event::WindowFocused(false));
    harness.run_steps(1);
    assert!(app(&harness).state().watch.as_ref().unwrap().is_paused);
}

#[test]
fn space_pauses_watch_too() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Watch").click();
    harness.run_steps(5);
    press(&mut harness, Key::Space);
    assert!(app(&harness).state().watch.as_ref().unwrap().is_paused);
    press(&mut harness, Key::Space);
    assert!(!app(&harness).state().watch.as_ref().unwrap().is_paused);
}
