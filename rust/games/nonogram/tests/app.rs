//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use nonogram::grids::draw;
use nonogram::model::{Cell, Kind, Mark, Tool};
use nonogram::pictures::picture;
use nonogram::{App, SOLUTION, state};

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

fn row(harness: &Test, row: usize) -> String {
    draw(&app(harness).state().grid).lines().nth(row).unwrap().to_owned()
}

fn button(harness: &mut Test, pos: Pos2, button: PointerButton, pressed: bool) {
    harness.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
    harness.run_steps(1);
}

fn click(harness: &mut Test, cell: Cell, which: PointerButton) {
    let pos = app(harness).cell_center(cell);
    harness.hover_at(pos);
    harness.run_steps(1);
    button(harness, pos, which, true);
    button(harness, pos, which, false);
}

fn key(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

#[test]
fn clicks_fill_right_clicks_cross_and_a_drag_paints_a_line() {
    let mut harness = harness();
    harness.run_steps(2);
    click(&mut harness, Cell { col: 0, row: 0 }, PointerButton::Primary);
    click(&mut harness, Cell { col: 1, row: 0 }, PointerButton::Secondary);
    assert_eq!(row(&harness, 0), "# x . . .");

    let from = app(&harness).cell_center(Cell { col: 0, row: 2 });
    harness.hover_at(from);
    harness.run_steps(1);
    button(&mut harness, from, PointerButton::Primary, true);
    harness.hover_at(app(&harness).cell_center(Cell { col: 2, row: 2 }));
    harness.run_steps(1);
    let to = app(&harness).cell_center(Cell { col: 3, row: 2 });
    harness.hover_at(to);
    harness.run_steps(1);
    assert_eq!(app(&harness).describe(), "Filling 4 squares.");
    button(&mut harness, to, PointerButton::Primary, false);
    assert_eq!(row(&harness, 2), "# # # # .");
    assert!(app(&harness).state().stroke.is_none());

    // A right-drag crosses out, here over the filled squares it started on.
    let from = app(&harness).cell_center(Cell { col: 1, row: 2 });
    harness.hover_at(from);
    harness.run_steps(1);
    button(&mut harness, from, PointerButton::Secondary, true);
    let to = app(&harness).cell_center(Cell { col: 4, row: 2 });
    harness.hover_at(to);
    harness.run_steps(1);
    button(&mut harness, to, PointerButton::Secondary, false);
    assert_eq!(row(&harness, 2), "# x x x .");

    harness.key_press_modifiers(Modifiers::COMMAND, Key::Z);
    harness.run_steps(1);
    assert_eq!(row(&harness, 2), "# # # # .");
}

#[test]
fn the_keyboard_moves_a_cursor_and_marks_squares() {
    let mut harness = harness();
    harness.run_steps(2);
    key(&mut harness, Key::ArrowRight);
    assert_eq!(app(&harness).cursor().map(|cursor| cursor.cell), Some(Cell { col: 0, row: 0 }));
    key(&mut harness, Key::ArrowRight);
    key(&mut harness, Key::ArrowDown);
    key(&mut harness, Key::Space);
    key(&mut harness, Key::ArrowRight);
    key(&mut harness, Key::X);
    assert_eq!(row(&harness, 1), ". # x . .");
    assert!(app(&harness).describe().starts_with("Crossed out square. Row 2: "), "{}", app(&harness).describe());

    // A key that repeats while held down marks only once.
    key(&mut harness, Key::ArrowRight);
    for repeat in [false, true, true] {
        harness.event(Event::Key { key: Key::Space, physical_key: None, pressed: true, repeat, modifiers: Modifiers::NONE });
    }
    harness.event(Event::Key { key: Key::Space, physical_key: None, pressed: false, repeat: false, modifiers: Modifiers::NONE });
    harness.run_steps(1);
    assert_eq!(app(&harness).state().grid[1][3], Mark::Filled);
}

#[test]
fn the_cross_button_swaps_what_the_mouse_buttons_do() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Cross").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).mode(), Tool::Cross);
    click(&mut harness, Cell { col: 0, row: 0 }, PointerButton::Primary);
    click(&mut harness, Cell { col: 1, row: 0 }, PointerButton::Secondary);
    assert_eq!(row(&harness, 0), "x # . . .");
}

#[test]
fn a_solved_picture_shows_the_result_and_new_game_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    let state = app(&harness).state().clone();
    let picture = picture(state.size, state.number.unwrap());
    for (row, line) in picture.grid.iter().enumerate() {
        for (col, mark) in line.iter().enumerate() {
            if *mark == Mark::Filled {
                click(&mut harness, Cell { col: col as i32, row: row as i32 }, PointerButton::Primary);
            }
        }
    }
    assert!(app(&harness).is_over());
    assert_eq!(app(&harness).describe(), format!("Solved! It’s {}.", picture.name));
    let best = app(&harness).state().best.get(&5).copied();
    assert!(best.is_some());
    assert_eq!(kit::storage::get("nonogram.best.5"), best.map(i64::from));
    assert!(!app(&harness).result_visible());
    harness.run_steps(120);
    assert!(app(&harness).result_visible());
    // The panel's New game, and the one under the board.
    assert_eq!(harness.get_all_by_label("New game").count(), 2);
    harness.get_by_label("See picture").click();
    harness.run_steps(2);
    assert!(!app(&harness).result_visible());
    harness.get_by_label("New game").click();
    harness.run_steps(2);
    assert!(!app(&harness).is_over());
    assert_eq!(app(&harness).state().grid, state::empty_grid(5));
    assert_ne!(app(&harness).state().number, state.number);
}

#[test]
fn the_size_and_puzzle_choices_start_new_puzzles() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("10 × 10").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().size, 10);
    harness.get_by_label("Random").click();
    harness.run_steps(2);
    assert_eq!((app(&harness).state().kind, app(&harness).state().name), (Kind::Random, None));
    click(&mut harness, Cell { col: 9, row: 9 }, PointerButton::Primary);
    assert_eq!(app(&harness).state().grid[9][9], Mark::Filled);
}
