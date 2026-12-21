//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::egui::{Event, Key, Modifiers, vec2};
use kit::{Random, Window};
use twentyone::model::{Phase, START_CHIPS};
use twentyone::{App, SOLUTION};

type Test = Harness<'static, Window<App>>;

fn harness(seed: u64) -> Test {
    kit::storage::use_memory();
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::with_random(SOLUTION, Random::seeded(seed)))
    })
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

/// Plays out a round with the keyboard: Enter, then S, until the round is over.
fn play_round(harness: &mut Test) {
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    if app(harness).state().phase == Phase::Player {
        harness.key_press(Key::S);
        harness.run_steps(2);
    }
    for _ in 0..100 {
        if app(harness).state().phase == Phase::Ready {
            break;
        }
        harness.run_steps(5);
    }
    assert_eq!(app(harness).state().phase, Phase::Ready);
}

#[test]
fn enter_deals_and_the_dealer_plays_after_stand() {
    let mut harness = harness(3);
    harness.run_steps(5);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    let state = app(&harness).state();
    assert_eq!((state.round, state.player.len(), state.deck.len()), (1, 2, 48));
    // Enter does nothing during a round.
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!((app(&harness).state().deck.len(), app(&harness).state().phase), (48, Phase::Player));
    {
        // Holding H down hits once: egui repeats the key, the game doesn't.
        let h = |pressed| Event::Key { key: Key::H, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
        harness.event(h(true));
        harness.run_steps(2);
        assert_eq!(app(&harness).state().deck.len(), 47);
        harness.event(h(true));
        harness.run_steps(2);
        assert_eq!(app(&harness).state().deck.len(), 47);
        harness.event(h(false));
        harness.run_steps(1);
    }
    if app(&harness).state().phase == Phase::Player {
        harness.key_press(Key::S);
        harness.run_steps(2);
        assert_ne!(app(&harness).state().phase, Phase::Player);
        // The dealer draws with a pause between cards, then the round is over.
        harness.run_steps(400);
    }
    let state = app(&harness).state();
    assert_eq!(state.phase, Phase::Ready);
    assert!(state.result.is_some());
    assert_eq!(state.chips, START_CHIPS + state.won);
}

#[test]
fn the_buttons_pick_a_bet_hit_and_stand() {
    let mut harness = harness(8);
    harness.run_steps(5);
    harness.get_by_label("25").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().bet, 25);
    harness.get_by_label("Deal").click();
    harness.run_steps(40);
    if app(&harness).state().phase == Phase::Player {
        harness.get_by_label("Hit").click();
        harness.run_steps(2);
        assert!(app(&harness).state().player.len() == 3 || app(&harness).state().phase != Phase::Player);
    }
    if app(&harness).state().phase == Phase::Player {
        harness.get_by_label("Stand").click();
        harness.run_steps(2);
        assert_ne!(app(&harness).state().phase, Phase::Player);
    }
    // A bet can't change during a round, and H does nothing between rounds.
    harness.run_steps(400);
    let before = app(&harness).state().clone();
    harness.key_press(Key::H);
    harness.run_steps(2);
    assert_eq!(app(&harness).state(), &before);
}

#[test]
fn running_out_of_chips_shows_the_result_and_new_game_starts_over() {
    let mut harness = harness(11);
    harness.run_steps(5);
    harness.get_by_label("25").click();
    harness.run_steps(2);
    let mut rounds = 0;
    while app(&harness).state().chips >= 5 && rounds < 200 {
        play_round(&mut harness);
        rounds += 1;
    }
    harness.run_steps(120);
    let buttons = harness.get_all_by_label("New game").count();
    assert_eq!(buttons, 2, "the result panel has its own New game button");
    let round = app(&harness).state().round;
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    let state = app(&harness).state();
    assert_eq!((state.chips, state.round, state.phase), (START_CHIPS, round + 1, Phase::Ready));
    assert_eq!(kit::storage::get("twentyone.best"), Some(i64::from(state.best)));
}
