//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fourinarow::model::{Disc, EMPTY_BOARD, Level, Opponent};
use fourinarow::{App, SOLUTION, game};
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

type Test = Harness<'static, Window<App>>;

fn harness() -> Test {
    kit::storage::use_memory();
    kit::storage::set("fourinarow.players", 1);
    kit::storage::set("fourinarow.level", 1);
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    })
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn discs(harness: &Test) -> usize {
    app(harness).state().board.iter().flatten().flatten().count()
}

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    for pressed in [true, false] {
        harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
}

/// Clicks a column high up, away from where the discs land.
fn click_column(harness: &mut Test, col: usize) {
    let pos = app(harness).space_rect(col, 0).center();
    click(harness, pos);
}

#[test]
fn two_players_take_turns_and_red_wins() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().players, 2);
    assert_eq!(app(&harness).readout(), "Red begins, with round discs. Yellow plays the square ones.");
    for col in [0, 0, 1, 1, 2] {
        click_column(&mut harness, col);
    }
    assert_eq!(app(&harness).readout(), "Red dropped a disc into column 3. Yellow’s turn.");
    harness.key_press(Key::Num2);
    harness.run_steps(2);
    harness.key_press(Key::Num4);
    harness.run_steps(2);
    assert_eq!(game::winner(&app(&harness).state().board).map(|won| won.disc), Some(Disc::Red));
    assert_eq!(app(&harness).readout(), "Red wins! Four across the bottom row.");
    assert_eq!(app(&harness).state().tally[Opponent::Friend as usize].red, 1);
    assert_eq!(kit::storage::get("fourinarow.tally.friend.red"), Some(1));

    harness.run_steps(70);
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board, EMPTY_BOARD);
}

#[test]
fn the_keyboard_cursor_starts_in_the_middle_and_drops_discs() {
    let mut harness = harness();
    harness.get_by_label("2").click();
    harness.run_steps(2);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(1);
    assert!(app(&harness).readout().starts_with("Column 4. "));
    harness.key_press(Key::End);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(1);
    assert!(app(&harness).readout().starts_with("Column 7. "));
    harness.key_press(Key::Home);
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board[5][0], Some(Disc::Red));
    for _ in 0..6 {
        harness.key_press(Key::Num5);
        harness.run_steps(1);
    }
    assert_eq!(discs(&harness), 7);
    assert!(app(&harness).readout().starts_with("Column 5 is full. "), "{}", app(&harness).readout());
}

#[test]
fn the_computer_answers_after_a_moment() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Hard").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Hard);
    click_column(&mut harness, 3);
    assert_eq!(discs(&harness), 1, "the computer waits a moment");
    assert_eq!(app(&harness).readout(), "The computer is thinking…");
    harness.run_steps(40);
    assert_eq!(discs(&harness), 2);
    assert_eq!(app(&harness).state().board[4][3], Some(Disc::Yellow), "Hard plays in the middle");
    assert_eq!(app(&harness).readout(), "The computer dropped a disc into column 4.");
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

#[test]
fn a_game_against_easy_ends() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Easy").click();
    harness.run_steps(2);
    for _ in 0..30 {
        let board = app(&harness).state().board;
        if fourinarow::state::is_over(&SOLUTION, &board) {
            break;
        }
        let col = *game::valid_columns(&board).last().unwrap();
        click_column(&mut harness, col);
        harness.run_steps(40);
    }
    let score = app(&harness).state().tally[Opponent::Easy as usize];
    assert_eq!(score.red + score.yellow + score.draws, 1);
}
