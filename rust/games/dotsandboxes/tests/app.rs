//! Plays the game through its window, without showing it, on the finished functions.

use dotsandboxes::model::{Dir, Level, Line, Player};
use dotsandboxes::{App, SOLUTION, game};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

type Test = Harness<'static, Window<App>>;

fn harness() -> Test {
    kit::storage::use_memory();
    kit::storage::set("dotsandboxes.players", 1);
    kit::storage::set("dotsandboxes.level", 1);
    kit::storage::set("dotsandboxes.size", 4);
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    })
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn across(col: i32, row: i32) -> Line {
    Line { dir: Dir::Across, col, row }
}

fn down(col: i32, row: i32) -> Line {
    Line { dir: Dir::Down, col, row }
}

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    for pressed in [true, false] {
        harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
}

fn click_line(harness: &mut Test, line: Line) {
    let pos = app(harness).line_center(line);
    click(harness, pos);
}

#[test]
fn two_players_play_a_whole_game_with_the_mouse() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    harness.get_by_label("3×3").click();
    harness.run_steps(2);
    assert_eq!((app(&harness).current().players, app(&harness).current().size), (2, 3));
    assert_eq!(kit::storage::get("dotsandboxes.size"), Some(3));
    assert_eq!(app(&harness).readout(), "Blue begins: draw a line between two dots.");

    for line in [across(0, 0), down(0, 0), across(0, 1)] {
        click_line(&mut harness, line);
    }
    assert_eq!(app(&harness).readout(), "Red’s turn.");
    click_line(&mut harness, down(1, 0));
    assert_eq!(app(&harness).current().game.owners[0][0], Some(Player::Red));
    assert_eq!(app(&harness).readout(), "Red took 1 box and goes again.");
    click_line(&mut harness, down(1, 0));
    assert_eq!(app(&harness).current().game.lines.len(), 4, "a drawn line can't be drawn again");

    for line in game::all_lines(3) {
        if !game::is_drawn(&app(&harness).current().game.lines, line) {
            click_line(&mut harness, line);
        }
    }
    assert!(game::is_over(&app(&harness).current().game));
    let scores = game::scores(&app(&harness).current().game.owners);
    assert_eq!(scores.blue + scores.red, 9);
    assert!(app(&harness).readout().ends_with(&format!(" {} to {}.", scores.blue, scores.red)));
    harness.run_steps(40);
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert!(app(&harness).current().game.lines.is_empty());
}

#[test]
fn the_keyboard_moves_the_cursor_and_draws() {
    let mut harness = harness();
    harness.run_steps(2);
    for key in [Key::ArrowRight, Key::ArrowRight, Key::ArrowDown] {
        harness.key_press(key);
        harness.run_steps(1);
    }
    assert!(app(&harness).readout().starts_with("B1 to B2: free. "));
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).current().game.lines, vec![down(1, 0)]);
    assert!(app(&harness).readout().starts_with("B1 to B2: drawn. "));
}

#[test]
fn the_computer_answers_after_a_moment_and_plays_to_the_end() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("3×3").click();
    harness.run_steps(2);
    harness.get_by_label("Easy").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).current().level, Level::Easy);
    click_line(&mut harness, across(0, 0));
    assert_eq!(app(&harness).current().game.lines.len(), 1, "the computer waits a moment");
    harness.run_steps(40);
    assert_eq!(app(&harness).current().game.lines.len(), 2, "then it draws a line");
    let mut rounds = 0;
    while !game::is_over(&app(&harness).current().game) && rounds < 200 {
        rounds += 1;
        if app(&harness).current().game.turn == Player::Blue {
            let lines = &app(&harness).current().game.lines;
            let line = game::all_lines(3).into_iter().find(|&line| !game::is_drawn(lines, line)).unwrap();
            click_line(&mut harness, line);
        }
        harness.run_steps(10);
    }
    let scores = game::scores(&app(&harness).current().game.owners);
    assert_eq!(scores.blue + scores.red, 9);
}

#[test]
fn level_buttons_do_nothing_with_two_players() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    harness.get_by_label("Easy").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).current().level, Level::Medium);
}
