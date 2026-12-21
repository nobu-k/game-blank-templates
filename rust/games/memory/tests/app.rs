//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use memory::model::Status;
use memory::{App, SOLUTION};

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

fn click_card(harness: &mut Test, index: usize) {
    let pos = app(harness).card_center(index);
    click(harness, pos);
}

/// Two face-down cards with the same picture.
fn a_pair(app: &App) -> (usize, usize) {
    let cards = &app.state().cards;
    let first = cards.iter().position(|card| card.status == Status::Down).expect("a card face down");
    let second = (first + 1..cards.len()).find(|&index| cards[index].picture == cards[first].picture).unwrap();
    (first, second)
}

#[test]
fn a_miss_turns_back_and_a_pair_stays_up() {
    let mut harness = harness();
    harness.run_steps(5);
    let cards = app(&harness).state().cards.clone();
    let miss = cards.iter().position(|card| card.picture != cards[0].picture).unwrap();
    click_card(&mut harness, 0);
    click_card(&mut harness, miss);
    assert_eq!(app(&harness).state().cards[0].status, Status::Up);
    assert_eq!(app(&harness).state().cards[miss].status, Status::Up);
    harness.run_steps(80);
    assert!(app(&harness).state().cards.iter().all(|card| card.status == Status::Down));

    let (first, second) = a_pair(app(&harness));
    click_card(&mut harness, first);
    click_card(&mut harness, second);
    harness.run_steps(60);
    assert_eq!(app(&harness).state().cards[first].status, Status::Found);
    assert_eq!(app(&harness).state().flips, 4);
}

#[test]
fn the_keyboard_moves_a_cursor_and_turns_cards_over() {
    let mut harness = harness();
    harness.run_steps(5);
    harness.key_press(Key::ArrowRight); // shows the cursor on card 0
    harness.key_press(Key::ArrowRight);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().cards[5].status, Status::Up);
    harness.key_press(Key::ArrowLeft);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().cards[4].status, Status::Up);
    assert_eq!(app(&harness).state().flips, 2);
}

#[test]
fn the_end_shows_the_result_and_new_game_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("6 × 6").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().cards.len(), 36);
    while app(&harness).state().cards.iter().any(|card| card.status == Status::Down) {
        let (first, second) = a_pair(app(&harness));
        click_card(&mut harness, first);
        click_card(&mut harness, second);
        harness.run_steps(55);
    }
    harness.run_steps(60);
    assert_eq!(app(&harness).state().best.get(&6), Some(&18));
    let buttons = harness.get_all_by_label("New game").count();
    assert_eq!(buttons, 2, "the result panel has its own New game button");
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert!(app(&harness).state().cards.iter().all(|card| card.status == Status::Down));
    assert_eq!(app(&harness).state().cards.len(), 36);
}
