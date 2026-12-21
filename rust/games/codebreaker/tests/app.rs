//! Plays the game through its window, without showing it, on the finished functions.

use codebreaker::model::{Answer, Status, Turn};
use codebreaker::{App, SOLUTION, game, saved, state};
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

fn press(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

const KEYS: [Key; 6] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6];

#[test]
fn a_whole_game_with_mouse_and_keys() {
    let mut harness = harness();
    harness.state_mut().0.set_state(state::start_game(vec![0, 4, 5, 2], None, 0));
    harness.run_steps(2);
    assert_eq!(app(&harness).readout_text(), "Pick 4 colors, then press Check.");
    for color in [0, 2, 2] {
        let pos = app(&harness).pick_rect(color).center();
        click(&mut harness, pos);
    }
    press(&mut harness, Key::Num2);
    assert_eq!(app(&harness).state().guess, vec![0, 2, 2, 1]);
    assert_eq!(app(&harness).readout_text(), "Red, blue, blue, yellow: press Check.");
    harness.get_by_label("Take back the last peg (Backspace)").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).readout_text(), "Red, blue, blue: 1 more to pick.");
    press(&mut harness, Key::Num2);
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().history, vec![Turn { guess: vec![0, 2, 2, 1], answer: Answer { right_place: 1, wrong_place: 1 } }]);
    assert_eq!(app(&harness).readout_text(), "Guess 1: ● 1 right place, ○ 1 wrong place");

    harness.get_by_label("Show").click();
    harness.run_steps(2);
    assert!(app(&harness).show_possible() && saved::load_show_possible());
    let expected = game::still_possible(&game::all_codes(4, 6), &app(&harness).state().history).len();
    assert_eq!(harness.state_mut().0.possible_count(), expected);

    for color in [0, 4, 5, 2] {
        press(&mut harness, KEYS[color]);
    }
    harness.get_by_label("Check").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Won);
    assert_eq!(app(&harness).readout_text(), "Cracked in 2 guesses!");
    assert_eq!(saved::load_best(), Some(2));
    assert!(!app(&harness).result_shows());
    harness.run_steps(40);
    assert!(app(&harness).result_shows());
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Playing);
    assert!(app(&harness).state().history.is_empty());
    assert_eq!(app(&harness).state().best, Some(2));
}

#[test]
fn give_up_shows_the_code_and_new_game_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    press(&mut harness, Key::Num3);
    harness.get_by_label("Give up").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::GaveUp);
    assert_eq!(app(&harness).readout_text(), "That was the code. Try another one!");
    press(&mut harness, Key::Num1);
    assert_eq!(app(&harness).state().guess, vec![2]);
    harness.run_steps(40);
    assert!(app(&harness).result_shows());
    harness.get_all_by_label("New game").next().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Playing);
    assert_eq!(app(&harness).state().round, 1);
}
