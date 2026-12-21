//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use lightsout::model::Cell;
use lightsout::{App, SOLUTION, game, state};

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

/// The next light the hint marks, asking for a hint first if none is marked.
fn next_marked(harness: &mut Test) -> Cell {
    if app(harness).state().hint.is_none() {
        harness.state_mut().0.hint();
        harness.run_steps(1);
    }
    app(harness).state().hint.as_ref().expect("a hint").cells[0]
}

#[test]
fn clicking_a_light_presses_it_and_restart_undoes_it() {
    let mut harness = harness();
    harness.run_steps(5);
    let before = app(&harness).state().board.clone();
    let cell = Cell { col: 2, row: 2 };
    let pos = app(&harness).cell_center(cell);
    click(&mut harness, pos);
    assert_eq!(app(&harness).state().board, game::press(before.clone(), cell));
    assert_eq!(app(&harness).state().presses, 1);

    harness.get_by_label("Restart").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board, before);
    assert_eq!(app(&harness).state().presses, 0);
}

#[test]
fn the_hint_button_marks_the_lights_to_press() {
    let mut harness = harness();
    harness.run_steps(5);
    harness.get_by_label("Hint").click();
    harness.run_steps(2);
    let board = &app(&harness).state().board;
    assert_eq!(app(&harness).state().hint, Some(state::hint_for(&SOLUTION, board)));
}

#[test]
fn the_keyboard_moves_a_cursor_from_the_middle_and_presses() {
    let mut harness = harness();
    harness.run_steps(5);
    let before = app(&harness).state().board.clone();
    // The first arrow puts the cursor in the middle; the next ones move it.
    for key in [Key::ArrowRight, Key::ArrowLeft, Key::ArrowUp] {
        harness.key_press(key);
        harness.run_steps(1);
    }
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board, game::press(before, Cell { col: 1, row: 1 }));
    assert_eq!(app(&harness).state().presses, 1);
}

#[test]
fn a_whole_game_ends_with_the_result_and_new_game_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    let mut presses = 0;
    while !game::is_solved(&app(&harness).state().board) {
        let cell = next_marked(&mut harness);
        let pos = app(&harness).cell_center(cell);
        click(&mut harness, pos);
        presses += 1;
        assert!(presses < 100, "the hints should solve the puzzle");
    }
    assert!(app(&harness).state().is_record);
    harness.run_steps(60);
    let buttons = harness.get_all_by_label("New game").count();
    assert_eq!(buttons, 2, "the result panel has its own New game button");
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert!(!game::is_solved(&app(&harness).state().board));
    assert_eq!(app(&harness).state().presses, 0);
    assert_eq!(app(&harness).state().best.get(&5), Some(&presses));
}

#[test]
fn a_smaller_board_comes_with_its_own_size_button() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("3 × 3").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().size, 3);
    assert_eq!(app(&harness).state().board.len(), 3);
}
