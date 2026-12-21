//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use samegame::model::Cell;
use samegame::{App, SOLUTION, game};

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

/// A cell whose group can be removed.
fn removable(app: &App) -> Cell {
    let board = &app.state().present.board;
    (0..board.len())
        .flat_map(|col| (0..board[col].len()).map(move |row| Cell { col: col as i32, row: row as i32 }))
        .find(|cell| game::is_removable(&game::group_at(board, *cell)))
        .expect("a new board has a group")
}

#[test]
fn clicking_a_group_removes_it_and_undo_brings_it_back() {
    let mut harness = harness();
    harness.run_steps(5);
    let cell = removable(app(&harness));
    let size = game::group_at(&app(&harness).state().present.board, cell).len();
    let pos = app(&harness).cell_center(cell);
    click(&mut harness, pos);
    assert_eq!(game::count_tiles(&app(&harness).state().present.board), 150 - size);
    assert_eq!(app(&harness).state().present.score, game::group_score(size));

    harness.get_by_label("Undo").click();
    harness.run_steps(2);
    assert_eq!(game::count_tiles(&app(&harness).state().present.board), 150);
}

#[test]
fn the_keyboard_moves_a_cursor_and_removes_groups() {
    let mut harness = harness();
    harness.run_steps(5);
    let target = removable(app(&harness));
    harness.key_press(Key::ArrowRight);
    for _ in 0..target.col {
        harness.key_press(Key::ArrowRight);
    }
    for _ in 0..target.row {
        harness.key_press(Key::ArrowUp);
    }
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert!(game::count_tiles(&app(&harness).state().present.board) < 150);
    harness.key_press(Key::U);
    harness.run_steps(2);
    assert_eq!(game::count_tiles(&app(&harness).state().present.board), 150);
}

#[test]
fn the_end_shows_the_result_and_new_game_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    while game::has_moves(&app(&harness).state().present.board) {
        let cell = removable(app(&harness));
        harness.state_mut().0.remove(cell);
        harness.run_steps(1);
    }
    harness.run_steps(60);
    let buttons = harness.get_all_by_label("New game").count();
    assert_eq!(buttons, 2, "the result panel has its own New game button");
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(game::count_tiles(&app(&harness).state().present.board), 150);
}
