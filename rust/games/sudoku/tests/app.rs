//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use sudoku::model::{Level, Position};
use sudoku::{App, SOLUTION, game};

type Test = Harness<'static, Window<App>>;

const DIGIT_KEYS: [Key; 10] = [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];

/// A game of the first easy puzzle.
fn harness() -> Test {
    kit::storage::use_memory();
    let mut harness = Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    });
    harness.state_mut().0.new_game(Level::Easy, 0);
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

fn click_cell(harness: &mut Test, cell: usize) {
    let pos = app(harness).cell_center(cell);
    click(harness, pos);
}

fn type_digit(harness: &mut Test, digit: u8) {
    harness.key_press(DIGIT_KEYS[digit as usize]);
    harness.run_steps(1);
}

fn first_empty(harness: &Test) -> usize {
    app(harness).state().grid.iter().position(|&digit| digit == 0).expect("an empty cell")
}

#[test]
fn clicking_a_cell_selects_it_and_typing_writes_and_erases() {
    let mut harness = harness();
    let cell = first_empty(&harness);
    click_cell(&mut harness, cell);
    assert_eq!(app(&harness).state().selected, Some(Position { row: cell / 9, col: cell % 9 }));
    type_digit(&mut harness, 5);
    assert_eq!(app(&harness).state().grid[cell], 5);
    harness.key_press(Key::Backspace);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().grid[cell], 0);
}

#[test]
fn the_keypad_and_the_pencil_button_put_marks_in() {
    let mut harness = harness();
    let cell = first_empty(&harness);
    click_cell(&mut harness, cell);
    harness.get_by_label("Pencil").click();
    harness.run_steps(2);
    for label in ["3", "7"] {
        harness.get_by_label(label).click();
        harness.run_steps(2);
    }
    assert_eq!(app(&harness).state().marks[cell], vec![3, 7]);
    assert_eq!(app(&harness).state().grid[cell], 0);
}

#[test]
fn the_arrow_keys_move_the_selection() {
    let mut harness = harness();
    for key in [Key::ArrowDown, Key::ArrowRight, Key::ArrowRight] {
        harness.key_press(key);
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().selected, Some(Position { row: 0, col: 2 }));
}

#[test]
fn fill_marks_and_hint_use_the_rules() {
    let mut harness = harness();
    harness.get_by_label("Fill marks").click();
    harness.run_steps(2);
    let grid = app(&harness).state().grid;
    let cell = first_empty(&harness);
    assert_eq!(app(&harness).state().marks[cell], game::candidates(&grid, cell));
    harness.get_by_label("Hint").click();
    harness.run_steps(2);
    let single = game::single_candidate(&grid).expect("an easy puzzle has a sure thing");
    assert_eq!(app(&harness).state().grid[single.cell], single.digit);
    assert_eq!(app(&harness).state().hints, 1);
}

#[test]
fn a_whole_game_ends_with_the_result_and_new_game_starts_over() {
    let mut harness = harness();
    let solution = app(&harness).state().solution;
    while let Some(cell) = app(&harness).state().grid.iter().position(|&digit| digit == 0) {
        click_cell(&mut harness, cell);
        type_digit(&mut harness, solution[cell]);
    }
    assert!(app(&harness).state().ended_at.is_some());
    assert!(app(&harness).state().is_record);
    assert_eq!(harness.get_all_by_label("New game").count(), 1, "the result waits a moment");
    harness.run_steps(40);
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    let seconds = app(&harness).state().best[&Level::Easy];
    assert_eq!(kit::storage::get("sudoku.best.easy"), Some(i64::from(seconds)));
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert!(app(&harness).state().ended_at.is_none());
    assert_ne!(app(&harness).state().number, 0, "a new game is another puzzle");
}

#[test]
fn give_up_shows_the_solution_and_a_level_button_starts_that_level() {
    let mut harness = harness();
    harness.get_by_label("Give up").click();
    harness.run_steps(2);
    let state = app(&harness).state();
    assert_eq!(state.shown, Some(state.solution));
    assert!(state.ended_at.is_some());
    harness.get_by_label("Hard").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Hard);
    assert_eq!(app(&harness).state().shown, None);
}
