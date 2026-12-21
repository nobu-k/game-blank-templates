//! Plays the game through its window, without showing it.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fivedice::model::{CATEGORIES, Category, GameState, Sheet};
use fivedice::{App, Rules, SOLUTION, game, state};
use kit::egui::{Key, vec2};
use kit::{Random, Window};

type Test = Harness<'static, Window<App>>;

fn harness_with(rules: Rules, seed: u64) -> Test {
    kit::storage::use_memory();
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::with_random(rules, Random::seeded(seed)))
    })
}

fn harness(seed: u64) -> Test {
    harness_with(SOLUTION, seed)
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn open_rows(harness: &Test) -> Vec<Category> {
    CATEGORIES.into_iter().filter(|category| !app(harness).state().sheet.contains_key(category)).collect()
}

#[test]
fn a_whole_game_with_the_mouse_and_the_keys() {
    let mut harness = harness(7);
    harness.run_steps(5);
    assert_eq!(app(&harness).describe(), "Turn 1 of 13: roll the dice.");
    for turn in 0..13 {
        if turn % 2 == 1 {
            harness.get_by_label("Roll").click();
        } else {
            harness.key_press(Key::Space);
        }
        harness.run_steps(2);
        assert_eq!(app(&harness).state().rolls, 1);
        assert!(app(&harness).describe().starts_with("Roll 1 of 3: "));
        // Keep the first die with the mouse and the second with a key, then roll again.
        harness.get_by_label("Die 1").click();
        harness.run_steps(1);
        harness.key_press(Key::Num2);
        harness.run_steps(2);
        assert_eq!(app(&harness).state().kept[..2], [true, true]);
        let first = app(&harness).state().dice[..2].to_vec();
        harness.key_press(Key::R);
        harness.run_steps(2);
        assert_eq!((app(&harness).state().dice[..2].to_vec(), app(&harness).state().rolls), (first, 2));
        let open = open_rows(&harness);
        if turn % 2 == 1 {
            let last = open[open.len() - 1];
            harness.get_by_label(last.name()).click();
            harness.run_steps(1);
            assert!(app(&harness).state().sheet.contains_key(&last));
        } else {
            harness.key_press(Key::ArrowDown);
            harness.run_steps(1);
            assert_eq!(app(&harness).focus(), Some(open[0]));
            harness.key_press(Key::Enter);
            harness.run_steps(1);
            assert!(app(&harness).state().sheet.contains_key(&open[0]));
        }
        harness.run_steps(3);
    }
    let state = app(&harness).state().clone();
    assert!(state::is_over(&state));
    let total = game::total_score(&state.sheet);
    assert_eq!(state.best, total);
    assert_eq!(kit::storage::get("fivedice.best"), Some(i64::from(total)));
    assert_eq!(app(&harness).describe(), format!("Game over with {total} points. A new best!"));
    harness.run_steps(40);
    assert!(app(&harness).result_shown());
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    let state = app(&harness).state();
    assert!(state.sheet.is_empty());
    assert_eq!(state.best, total);
}

#[test]
fn the_arrows_go_through_the_open_rows() {
    let mut harness = harness(1);
    harness.run_steps(2);
    let sheet: Sheet = [(Category::Twos, 4), (Category::ThreeKind, 0)].into_iter().collect();
    harness.state_mut().0.set_state(GameState { dice: vec![2, 2, 3, 4, 5], rolls: 1, sheet, ..state::start_game(0, 0) });
    harness.run_steps(2);
    let steps = [
        (Key::ArrowUp, Category::Ones),
        (Key::ArrowDown, Category::Threes),
        (Key::ArrowRight, Category::FullHouse),
        (Key::ArrowRight, Category::FullHouse),
        (Key::ArrowUp, Category::FourKind),
        (Key::ArrowUp, Category::Sixes),
        (Key::ArrowLeft, Category::Sixes),
        (Key::ArrowRight, Category::FiveKind),
    ];
    for (key, focus) in steps {
        harness.key_press(key);
        harness.run_steps(1);
        assert_eq!(app(&harness).focus(), Some(focus), "after {key:?}");
    }
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().sheet.get(&Category::FiveKind), Some(&0));
    assert_eq!(app(&harness).focus(), None);
}

#[test]
fn holding_space_rolls_once_and_the_new_game_button_starts_over() {
    let mut harness = harness(3);
    harness.run_steps(2);
    // Held down: the key repeats, the roll doesn't.
    let space = |pressed, repeat| kit::egui::Event::Key { key: Key::Space, physical_key: None, pressed, repeat, modifiers: Default::default() };
    harness.event(space(true, false));
    harness.run_steps(1);
    harness.event(space(true, true));
    harness.run_steps(1);
    harness.event(space(false, false));
    harness.run_steps(1);
    assert_eq!(app(&harness).state().rolls, 1);
    harness.key_press(Key::ArrowDown);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().sheet.len(), 1);
    harness.get_by_label("New game").click();
    harness.run_steps(2);
    assert!(app(&harness).state().sheet.is_empty());
    assert_eq!(app(&harness).state().rolls, 0);
}

/// Like the starters in learn/fivedice: too simple, but they run.
const STARTERS: Rules = Rules {
    roll_dice: |dice, _, _| dice.to_vec(),
    count_faces: |_| [0; 7],
    sum_of_dice: |_| 0,
    upper_score: |_, _| 0,
    has_of_a_kind: |counts, n| counts.contains(&n),
    is_full_house: |_| false,
    longest_run: |_| 1,
    score_for: |category, dice| if category == Category::Chance { game::sum_of_dice(dice) } else { 0 },
    upper_bonus: |_| 35,
    total_score: |_| 0,
};

#[test]
fn the_app_runs_on_the_starters() {
    let mut harness = harness_with(STARTERS, 5);
    harness.run_steps(2);
    for _ in 0..13 {
        harness.key_press(Key::Space);
        harness.run_steps(20);
        assert_eq!(app(&harness).state().dice, vec![1; 5]);
        harness.key_press(Key::Num1);
        harness.key_press(Key::ArrowDown);
        harness.key_press(Key::Enter);
        harness.run_steps(20);
    }
    assert!(state::is_over(app(&harness).state()));
    assert_eq!(app(&harness).state().best, 0);
    harness.run_steps(40);
    assert!(app(&harness).result_shown());
}

#[test]
fn odd_dice_from_an_unfinished_step_dont_crash_the_app() {
    // Four dice, one of them a 0: a roll that forgot to add 1, and lost a die.
    let rules = Rules { roll_dice: |_, _, _| vec![0, 5, 2, 3], ..SOLUTION };
    let mut harness = harness_with(rules, 5);
    harness.run_steps(2);
    harness.key_press(Key::Space);
    harness.run_steps(40);
    assert!(app(&harness).describe().starts_with("Roll 1 of 3: 0 5 2 3"));
    harness.key_press(Key::Num4);
    harness.key_press(Key::Num5);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().kept, vec![false, false, false, true, false]);
    harness.key_press(Key::Space);
    harness.run_steps(40);
    assert_eq!(app(&harness).state().rolls, 2);
}
