//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use pegsolitaire::drawing::SOLVED;
use pegsolitaire::model::{CENTER, Cell};
use pegsolitaire::{App, SOLUTION, game, state};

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

fn board(harness: &Test) -> pegsolitaire::model::Board {
    state::current_board(app(harness).state()).clone()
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

fn click_cell(harness: &mut Test, col: i32, row: i32) {
    let pos = app(harness).cell_center(Cell { col, row });
    click(harness, pos);
}

#[test]
fn clicking_a_peg_and_a_hole_jumps_and_undo_takes_it_back() {
    let mut harness = harness();
    harness.run_steps(5);
    click_cell(&mut harness, 3, 1);
    assert_eq!(app(&harness).state().picked, Some(Cell { col: 3, row: 1 }));
    click_cell(&mut harness, 3, 3);
    assert_eq!(app(&harness).state().history.len(), 2);
    assert!(!game::peg_at(&board(&harness), Cell { col: 3, row: 2 }));
    assert!(game::peg_at(&board(&harness), CENTER));

    harness.get_by_label("Undo").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().history.len(), 1);
    assert_eq!(game::pegs_left(&board(&harness)), 32);
}

#[test]
fn a_peg_can_be_dragged_to_a_hole() {
    let mut harness = harness();
    harness.run_steps(5);
    let from = app(&harness).cell_center(Cell { col: 3, row: 5 });
    let to = app(&harness).cell_center(Cell { col: 3, row: 3 });
    harness.hover_at(from);
    harness.run_steps(1);
    button(&mut harness, from, true);
    for step in 1..=10 {
        harness.hover_at(from + (to - from) * step as f32 / 10.0);
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().picked, Some(Cell { col: 3, row: 5 }));
    button(&mut harness, to, false);
    harness.run_steps(2);
    let after = board(&harness);
    assert!(game::peg_at(&after, CENTER));
    assert!(!game::peg_at(&after, Cell { col: 3, row: 4 }));
    assert!(!game::peg_at(&after, Cell { col: 3, row: 5 }));
}

#[test]
fn the_keyboard_moves_a_cursor_skips_the_corners_and_jumps() {
    let mut harness = harness();
    harness.run_steps(5);
    // The first arrow puts the cursor in the middle; the next ones move it.
    for key in [Key::ArrowUp, Key::ArrowUp, Key::ArrowUp, Key::Enter, Key::ArrowDown, Key::ArrowDown, Key::Enter] {
        harness.key_press(key);
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().history.len(), 2);
    assert!(game::peg_at(&board(&harness), CENTER));
    // Left from row 1 reaches column 2, then stops at the corner.
    for key in [Key::ArrowUp, Key::ArrowUp, Key::ArrowLeft, Key::ArrowLeft, Key::ArrowLeft, Key::Enter] {
        harness.key_press(key);
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().picked, Some(Cell { col: 2, row: 1 }));
    harness.key_press(Key::Escape);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().picked, None);
    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().history.len(), 1);
}

#[test]
fn a_whole_game_ends_with_the_result_and_play_again_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    for ((from_col, from_row), (to_col, to_row)) in SOLVED {
        click_cell(&mut harness, from_col, from_row);
        click_cell(&mut harness, to_col, to_row);
    }
    assert!(app(&harness).is_over());
    assert_eq!(app(&harness).state().best, Some(1));
    assert!(app(&harness).state().is_record);
    assert_eq!(game::rating_for(1, game::peg_at(&board(&harness), CENTER)), "Perfect!");
    harness.run_steps(60);
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().history.len(), 1);
    assert_eq!(app(&harness).state().best, Some(1));
}
