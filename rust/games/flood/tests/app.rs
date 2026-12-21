//! Plays the game through its window, without showing it, on the finished functions.

use std::collections::BTreeMap;

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use flood::drawing::board_from;
use flood::model::{CORNER, Cell, LastMove};
use flood::{App, SOLUTION, state};
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

type Test = Harness<'static, Window<App>>;

/// The same board as the Python test: diagonal stripes, two squares wide.
const BOARD: &str = "
0 0 1 1 2 2 3 3 4 4
0 1 1 2 2 3 3 4 4 5
1 1 2 2 3 3 4 4 5 5
1 2 2 3 3 4 4 5 5 0
2 2 3 3 4 4 5 5 0 0
2 3 3 4 4 5 5 0 0 1
3 3 4 4 5 5 0 0 1 1
3 4 4 5 5 0 0 1 1 2
4 4 5 5 0 0 1 1 2 2
4 5 5 0 0 1 1 2 2 3";

fn harness() -> Test {
    kit::storage::use_memory();
    Harness::builder().with_size(vec2(1040.0, 860.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    })
}

/// A harness playing a known small board.
fn on_board(drawing: &str) -> Test {
    let mut harness = harness();
    let board = board_from(drawing);
    harness.state_mut().0.set_state(state::start_game(board.len(), board, BTreeMap::new()));
    harness.run_steps(2);
    harness
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn readout(harness: &mut Test) -> String {
    harness.state_mut().0.readout()
}

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    for pressed in [true, false] {
        harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
}

#[test]
fn colors_floods_and_the_line_under_the_board_tell_what_happens() {
    let mut harness = on_board(BOARD);
    assert_eq!(readout(&mut harness), "Fill the board with one color in 19 moves. Your region has 3 of 100 squares.");

    let pos = app(&harness).palette_center(1);
    harness.hover_at(pos);
    harness.run_steps(1);
    assert_eq!(readout(&mut harness), "Yellow: your region would grow to 10 of 100 squares (+7).");
    click(&mut harness, pos);
    assert_eq!(app(&harness).state().moves, 1);
    assert_eq!(readout(&mut harness), "Yellow: 7 squares joined. Your region has 10 of 100 squares.");

    harness.hover_at(Pos2::new(5.0, 5.0));
    harness.run_steps(1);
    assert_eq!(readout(&mut harness), "Yellow: 7 squares joined. Your region has 10 of 100 squares.");

    harness.key_press(Key::Num3);
    harness.run_steps(1);
    assert_eq!(readout(&mut harness), "Blue: 11 squares joined. Your region has 21 of 100 squares.");

    let pos = app(&harness).cell_center(Cell { col: 9, row: 3 });
    harness.hover_at(pos);
    harness.run_steps(1);
    assert_eq!(readout(&mut harness), "Red: no squares would join your region.");

    let pos = app(&harness).cell_center(Cell { col: 6, row: 0 });
    click(&mut harness, pos);
    assert_eq!(app(&harness).state().last, Some(LastMove { color: 3, gained: 15 }));

    harness.get_by_label("Hint").click();
    harness.run_steps(2);
    let hint = app(&harness).state().hint.expect("a hint");
    assert!(readout(&mut harness).starts_with("Hint: "), "{}", readout(&mut harness));
    assert_eq!(hint, flood::game::best_color(&app(&harness).state().board));

    harness.get_by_label("Restart").click();
    harness.run_steps(2);
    assert_eq!((app(&harness).state().moves, &app(&harness).state().board), (0, &board_from(BOARD)));
}

#[test]
fn the_keyboard_moves_a_cursor_and_picks_the_color_under_it() {
    let mut harness = on_board(BOARD);
    harness.hover_at(Pos2::new(5.0, 5.0));
    harness.key_press(Key::ArrowDown);
    harness.run_steps(1);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(1);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(1);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(flood::game::color_at(&app(&harness).state().board, CORNER), 1, "the square at col 2, row 0 is yellow");
    harness.key_press(Key::R);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().moves, 0);
}

#[test]
fn winning_shows_the_result_and_new_game_starts_over() {
    let mut harness = on_board("0 1\n1 1");
    harness.key_press(Key::Num2);
    harness.run_steps(60);
    assert_eq!(readout(&mut harness), "The whole board is yellow, after 1 move.");
    assert_eq!(kit::storage::get("flood.best.2"), Some(1));
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().moves, 0);
    assert_eq!(app(&harness).state().board.len(), 2, "a new board of the same size");
}

#[test]
fn running_out_offers_to_try_again_and_sizes_change_the_board() {
    let mut harness = on_board(BOARD);
    for turn in 0..19 {
        harness.key_press([Key::Num5, Key::Num6][turn % 2]);
        harness.run_steps(1);
    }
    harness.run_steps(60);
    assert_eq!(readout(&mut harness), "No moves left. Your region has 3 of 100 squares.");
    harness.get_by_label("Try again").click();
    harness.run_steps(2);
    assert_eq!((app(&harness).state().moves, &app(&harness).state().board), (0, &board_from(BOARD)));

    harness.get_by_label("Large").click();
    harness.run_steps(2);
    assert_eq!((app(&harness).state().size, app(&harness).state().board.len()), (18, 18));
}

#[test]
fn the_game_runs_on_starters() {
    // The starters in learn/flood: every square red, no neighbors, nothing changes.
    let rules = flood::Rules {
        color_at: |_, _| 0,
        neighbors_of: |_, _| Vec::new(),
        recolor: |board, _, _| board,
        region: |_| vec![CORNER],
        is_one_color: |_| false,
        moves_left: |_, limit| limit,
        region_size_after: |_, _| 1,
        best_color: |_| 0,
        random_board: |size, colors, _| (0..size).map(|row| (0..size).map(|col| ((col + row) / 2 % colors as usize) as u8).collect()).collect(),
    };
    kit::storage::use_memory();
    let mut harness = Harness::builder().with_size(vec2(1040.0, 860.0)).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(rules))
    });
    harness.run_steps(5);
    for key in [Key::Num2, Key::H, Key::ArrowDown, Key::Enter] {
        harness.key_press(key);
        harness.run_steps(2);
    }
    assert_eq!(harness.state().0.state().moves, 1);
    harness.key_press(Key::N);
    harness.run_steps(2);
    assert_eq!(harness.state().0.state().moves, 0);
}
