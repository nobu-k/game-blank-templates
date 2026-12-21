//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use tictactoe::model::{EMPTY_BOARD, Level, Mark, Opponent};
use tictactoe::{App, SOLUTION, game};

type Test = Harness<'static, Window<App>>;

fn harness() -> Test {
    kit::storage::use_memory();
    kit::storage::set("tictactoe.players", 1);
    kit::storage::set("tictactoe.level", 1);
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

fn click_square(harness: &mut Test, square: usize) {
    let pos = app(harness).square_rects()[square].center();
    click(harness, pos);
}

#[test]
fn two_players_take_turns_and_x_wins() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().players, 2);
    for square in [0, 3, 1, 4] {
        click_square(&mut harness, square);
    }
    click_square(&mut harness, 4);
    assert_eq!(app(&harness).state().board.iter().flatten().count(), 4, "a taken square stays as it is");
    harness.key_press(Key::Num3);
    harness.run_steps(2);
    assert_eq!(game::winner(&app(&harness).state().board), Some(Mark::X));
    assert_eq!(app(&harness).state().tally[Opponent::Friend as usize].x, 1);
    assert_eq!(kit::storage::get("tictactoe.tally.friend.x"), Some(1));

    harness.run_steps(70);
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board, EMPTY_BOARD);
}

#[test]
fn the_keyboard_cursor_starts_in_the_center_and_places_marks() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.key_press(Key::ArrowLeft);
    harness.key_press(Key::ArrowUp);
    harness.key_press(Key::ArrowUp);
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board[0], Some(Mark::X));
}

#[test]
fn the_computer_answers_after_a_moment() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Hard").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Hard);
    click_square(&mut harness, 0);
    assert_eq!(app(&harness).state().board.iter().flatten().count(), 1, "the computer waits a moment");
    harness.run_steps(40);
    assert_eq!(app(&harness).state().board[4], Some(Mark::O), "Hard answers a corner with the center");
}

#[test]
fn level_buttons_do_nothing_with_two_players() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    harness.get_by_label("Easy").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Medium);
}
