//! Plays the game through its window, without showing it.

use std::sync::{Mutex, MutexGuard};

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use wordguess::app::key_text;
use wordguess::model::{Entry, LetterState, News, Status, Streak};
use wordguess::{App, Rules, SOLUTION, saved, state};

type Test = Harness<'static, Window<App>>;

/// The tests share the saved streak, so the ones that save it take turns.
static SAVED: Mutex<()> = Mutex::new(());

fn one_at_a_time() -> MutexGuard<'static, ()> {
    SAVED.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

fn harness_with(rules: Rules) -> Test {
    kit::storage::use_memory();
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(rules))
    })
}

/// A game of word, from a streak.
fn harness(word: &'static str, streak: Streak) -> Test {
    let mut harness = harness_with(SOLUTION);
    harness.state_mut().0.set_state(state::start_game(Entry { word, category: "Test" }, streak, 0, News::Start));
    harness.run_steps(2);
    harness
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

fn click_key(harness: &mut Test, letter: char) {
    let pos = app(harness).key_rect(letter).center();
    click(harness, pos);
}

fn press(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

#[test]
fn keys_come_as_the_browser_names_them() {
    assert_eq!(key_text(Key::A, false), "a");
    assert_eq!(key_text(Key::A, true), "A");
    assert_eq!(key_text(Key::Enter, false), "Enter");
    assert_eq!(key_text(Key::Num7, false), "7");
}

#[test]
fn a_whole_game_with_mouse_and_keys() {
    let _turn = one_at_a_time();
    let mut harness = harness("PUPPY", Streak { current: 1, best: 1 });
    assert_eq!(app(&harness).readout_text(), "Guess the word, one letter at a time.");
    click_key(&mut harness, 'P');
    assert_eq!(app(&harness).state().guessed, vec!['P']);
    assert_eq!(app(&harness).readout_text(), "Yes, P is in the word!");
    click_key(&mut harness, 'P');
    assert_eq!(app(&harness).state().guessed, vec!['P'], "a used key can't be pressed");
    press(&mut harness, Key::E);
    assert_eq!(app(&harness).readout_text(), "No E in this word.");
    assert_eq!(app(&harness).misses(), vec!['E']);
    assert_eq!(app(&harness).left(), 6);
    assert!(harness.query_by_label("E, not in the word").is_some());
    assert!(harness.query_by_label("P, in the word").is_some());
    press(&mut harness, Key::E);
    assert_eq!(app(&harness).readout_text(), "You tried E already.");
    press(&mut harness, Key::U);
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().status, Status::Playing, "Enter does nothing during a game");
    press(&mut harness, Key::Y);
    assert_eq!(app(&harness).state().status, Status::Won);
    assert_eq!(app(&harness).readout_text(), "You found PUPPY with 6 balloons left!");
    assert_eq!(saved::load_streak(), Streak { current: 2, best: 2 });
    assert!(!app(&harness).result_shows());
    harness.run_steps(40);
    assert!(app(&harness).result_shows());
    assert!(harness.query_by_label("Next word").is_some());
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().status, Status::Playing);
    assert_eq!(app(&harness).state().round, 1);
    assert_eq!(app(&harness).state().streak, Streak { current: 2, best: 2 });
}

#[test]
fn losing_shows_the_word_and_next_word_starts_over() {
    let _turn = one_at_a_time();
    let mut harness = harness("CAT", Streak { current: 3, best: 3 });
    for key in [Key::B, Key::D, Key::E, Key::F, Key::G, Key::H, Key::C, Key::I] {
        press(&mut harness, key);
    }
    assert_eq!(app(&harness).state().status, Status::Lost);
    assert_eq!(app(&harness).left(), 0);
    assert_eq!(app(&harness).readout_text(), "Out of balloons. The word was CAT.");
    let tiles = app(&harness).tiles();
    assert_eq!(tiles.iter().map(|tile| tile.0).collect::<Vec<_>>(), vec![Some('C'), Some('A'), Some('T')]);
    assert_eq!(saved::load_streak(), Streak { current: 0, best: 3 });
    harness.run_steps(40);
    harness.get_by_label("Next word").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Playing);
    assert!(app(&harness).state().guessed.is_empty());
}

#[test]
fn new_word_halfway_ends_the_streak() {
    let _turn = one_at_a_time();
    let mut harness = harness("CAT", Streak { current: 4, best: 4 });
    press(&mut harness, Key::C);
    harness.get_by_label("New word").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().streak, Streak { current: 0, best: 4 });
    assert_eq!(app(&harness).readout_text(), "A new word, and your streak starts again.");
    assert_eq!(saved::load_streak(), Streak { current: 0, best: 4 });
}

#[test]
fn ctrl_and_held_keys_do_not_guess() {
    let _turn = one_at_a_time();
    let mut harness = harness("CAT", Streak::default());
    harness.key_press_modifiers(Modifiers::CTRL, Key::C);
    harness.run_steps(1);
    assert!(app(&harness).state().guessed.is_empty());
    // Held down: egui sends the key again and again, as repeats.
    for _ in 0..3 {
        harness.event(Event::Key { key: Key::X, physical_key: None, pressed: true, repeat: false, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().guessed, vec!['X']);
    assert_eq!(app(&harness).readout_text(), "No X in this word.", "not: you tried X already");
}

/// The functions as a learner starts with them.
const STARTERS: Rules = Rules {
    masked_word: |word, _| "_".repeat(word.len()),
    letter_for_key: |_| None,
    is_miss: |_, _| false,
    misses_left: |_, _, chances| chances,
    add_guess: |mut guessed, letter| {
        guessed.push(letter);
        guessed
    },
    letter_state: |_, _, _| LetterState::Unused,
    is_won: |_, _| false,
    pick_word: |words, _| words[0],
    streak_after: |streak, _| streak,
};

#[test]
fn the_game_runs_on_the_starters() {
    let _turn = one_at_a_time();
    let mut harness = harness_with(STARTERS);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().entry.word, "BANANA");
    click_key(&mut harness, 'A');
    click_key(&mut harness, 'Z');
    click_key(&mut harness, 'A');
    assert_eq!(app(&harness).state().guessed, vec!['A', 'Z', 'A']);
    assert_eq!(app(&harness).readout_text(), "Yes, A is in the word!");
    press(&mut harness, Key::B);
    assert_eq!(app(&harness).state().guessed.len(), 3, "typing needs letter_for_key");
    harness.get_by_label("New word").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().entry.word, "BANANA");
}
