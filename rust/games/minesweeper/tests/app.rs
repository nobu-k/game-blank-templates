//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use minesweeper::model::{Cell, Phase};
use minesweeper::{App, SOLUTION, game};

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

fn click(harness: &mut Test, cell: Cell, button: PointerButton) {
    let pos: Pos2 = app(harness).cell_center(cell);
    harness.hover_at(pos);
    harness.run_steps(1);
    for pressed in [true, false] {
        harness.event(Event::PointerButton { pos, button, pressed, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
}

fn cells(size: usize) -> impl Iterator<Item = Cell> {
    (0..size).flat_map(move |row| (0..size).map(move |col| Cell { col, row }))
}

#[test]
fn clicks_dig_right_clicks_flag_and_the_keyboard_does_both() {
    let mut harness = harness();
    harness.run_steps(5);
    click(&mut harness, Cell { col: 4, row: 4 }, PointerButton::Primary);
    let state = app(&harness).state().clone();
    assert_eq!(state.phase, Phase::Playing);
    assert!(state.board[4][4].is_revealed);

    let covered = cells(9).find(|cell| !state.board[cell.row][cell.col].is_revealed).unwrap();
    click(&mut harness, covered, PointerButton::Secondary);
    assert!(app(&harness).state().board[covered.row][covered.col].is_flagged);
    assert_eq!(game::mines_left(&app(&harness).state().board, 10), 9);
    click(&mut harness, covered, PointerButton::Secondary);
    assert!(!app(&harness).state().board[covered.row][covered.col].is_flagged);

    // Away from the board, the keyboard cursor starts in the top left corner.
    harness.hover_at(Pos2::new(5.0, 5.0));
    harness.run_steps(1);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(1);
    let was = app(&harness).state().board[0][0];
    harness.key_press(Key::F);
    harness.run_steps(1);
    let now = app(&harness).state().board[0][0];
    assert_eq!(now.is_flagged, if was.is_revealed { was.is_flagged } else { !was.is_flagged });
    harness.key_press(Key::ArrowRight);
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    let target = Cell { col: 1, row: 1 };
    let before = app(&harness).state().board.clone();
    harness.key_press(Key::Enter);
    harness.run_steps(1);
    let square = app(&harness).state().board[target.row][target.col];
    assert!(square.is_revealed || before[target.row][target.col].is_flagged);
}

#[test]
fn revealing_every_safe_square_wins_and_new_game_starts_over() {
    let mut harness = harness();
    harness.run_steps(2);
    click(&mut harness, Cell { col: 4, row: 4 }, PointerButton::Primary);
    let board = app(&harness).state().board.clone();
    for cell in cells(9).filter(|cell| !board[cell.row][cell.col].is_mine && !board[cell.row][cell.col].is_revealed) {
        if !app(&harness).state().board[cell.row][cell.col].is_revealed {
            click(&mut harness, cell, PointerButton::Primary);
        }
    }
    assert_eq!(app(&harness).state().phase, Phase::Won);
    harness.run_steps(40);
    harness.get_by_label("See board");
    let buttons = harness.get_all_by_label("New game").count();
    assert_eq!(buttons, 2, "the result panel has its own New game button");
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().phase, Phase::Ready);
    assert!(app(&harness).state().best.contains_key("beginner"));
}

#[test]
fn a_mine_loses_and_see_board_hides_the_result() {
    let mut harness = harness();
    harness.run_steps(2);
    click(&mut harness, Cell { col: 4, row: 4 }, PointerButton::Primary);
    let board = app(&harness).state().board.clone();
    let mine = cells(9).find(|cell| board[cell.row][cell.col].is_mine).unwrap();
    click(&mut harness, mine, PointerButton::Primary);
    assert_eq!(app(&harness).state().phase, Phase::Lost);
    assert_eq!(app(&harness).state().exploded, vec![mine]);
    harness.run_steps(40);
    harness.get_by_label("See board").click();
    harness.run_steps(2);
    assert!(harness.query_by_label("See board").is_none());
    assert_eq!(harness.get_all_by_label("New game").count(), 1);
}

#[test]
fn the_levels_change_the_board() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Intermediate").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board.len(), 16);
    assert_eq!(app(&harness).state().level.mines, 40);
}
