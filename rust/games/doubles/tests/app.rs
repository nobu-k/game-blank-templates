//! Plays the game through its window, without showing it, on the finished functions.

use doubles::drawing::{board_from, draw};
use doubles::model::Direction;
use doubles::{App, SOLUTION};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

type Test = Harness<'static, Window<App>>;

fn harness() -> Test {
    kit::storage::use_memory();
    Harness::builder().with_size(vec2(1040.0, 780.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    })
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn start(harness: &mut Test, drawing: &str) {
    harness.state_mut().0.start_with(board_from(drawing));
    harness.run_steps(30);
}

fn key(harness: &mut Test, key: kit::egui::Key, physical_key: Option<Key>, modifiers: Modifiers, repeat: bool) {
    harness.event(Event::Key { key, physical_key, pressed: true, repeat, modifiers });
    harness.event(Event::Key { key, physical_key, pressed: false, repeat: false, modifiers });
    harness.run_steps(2);
}

fn drag(harness: &mut Test, from: Pos2, to: Pos2) {
    harness.hover_at(from);
    harness.run_steps(1);
    harness.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    harness.run_steps(1);
    for step in 1..=6 {
        harness.hover_at(from + (to - from) * step as f32 / 6.0);
        harness.run_steps(1);
    }
    harness.event(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    harness.run_steps(2);
}

fn moves(harness: &Test) -> usize {
    app(harness).state().previous.is_some() as usize
}

#[test]
fn the_arrow_keys_slide_the_tiles_and_say_what_happened() {
    let mut harness = harness();
    start(&mut harness, "2 2 . .\n. . . .\n. . . .\n. . . .");
    assert_eq!(app(&harness).readout(), "Slide the tiles with the arrow keys. Equal tiles join up.");
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(30);
    assert_eq!(app(&harness).state().present.board[0][0], 4);
    assert_eq!(app(&harness).state().present.score, 4);
    assert_eq!(app(&harness).readout(), "Slid left: one pair joined, +4.");
    assert_eq!(kit::storage::get("doubles.best"), Some(4));
}

#[test]
fn a_held_key_moves_once() {
    let mut harness = harness();
    start(&mut harness, ". . . 2\n. . . .\n. . . .\n. . . .");
    let press = |pressed| Event::Key { key: Key::ArrowLeft, physical_key: None, pressed, repeat: false, modifiers: Modifiers::NONE };
    harness.event(press(true));
    harness.run_steps(2);
    let after = app(&harness).state().clone();
    assert_eq!(after.present.board[0][0], 2);
    // Pressed again before it was let go: the key repeats, and that does nothing.
    harness.event(press(true));
    harness.run_steps(2);
    assert_eq!(app(&harness).state(), &after, "a held key moves once");
    harness.event(press(false));
    harness.run_steps(2);
    harness.event(press(true));
    harness.run_steps(2);
    assert_ne!(app(&harness).state(), &after, "let go and pressed again, it tries again");
}

#[test]
fn w_a_s_d_go_by_their_place_on_the_keyboard() {
    let mut harness = harness();
    start(&mut harness, ". . . .\n. . . .\n. . . .\n2 . . .");
    // On a French keyboard, the key where W is says Z.
    key(&mut harness, Key::Z, Some(Key::W), Modifiers::NONE, false);
    assert_eq!(app(&harness).state().present.direction, Some(Direction::Up));
    key(&mut harness, Key::D, None, Modifiers::NONE, false);
    assert_eq!(app(&harness).state().present.direction, Some(Direction::Right));
    let before = app(&harness).state().present.clone();
    key(&mut harness, Key::S, None, Modifiers::CTRL, false);
    assert_eq!(app(&harness).state().present, before, "Ctrl+S is not a move");
}

#[test]
fn u_and_ctrl_z_take_back_one_move() {
    let mut harness = harness();
    start(&mut harness, "2 2 . .\n. . . .\n. . . .\n. . . .");
    let first = app(&harness).state().present.clone();
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(2);
    key(&mut harness, Key::U, None, Modifiers::NONE, false);
    assert_eq!(app(&harness).state().present, first);
    assert_eq!(app(&harness).readout(), "You took back the last move.");
    assert_eq!(moves(&harness), 0);

    harness.key_press(Key::ArrowLeft);
    harness.run_steps(2);
    key(&mut harness, Key::Z, None, Modifiers::COMMAND, false);
    assert_eq!(app(&harness).state().present, first);
    key(&mut harness, Key::Z, None, Modifiers::COMMAND, false);
    assert_eq!(app(&harness).state().present, first, "only one move comes back");
}

#[test]
fn a_drag_across_the_board_is_one_move_and_a_blocked_one_says_so() {
    let mut harness = harness();
    start(&mut harness, ". . . 2\n. . . .\n. . . .\n. . . .");
    let from = app(&harness).center_of(1, 1);
    drag(&mut harness, from, from + vec2(200.0, 0.0));
    assert_eq!(app(&harness).readout(), "Nothing can slide right.");
    assert_eq!(moves(&harness), 0);

    drag(&mut harness, from, from + vec2(0.0, 220.0));
    harness.run_steps(30);
    let state = app(&harness).state();
    assert_eq!(state.present.direction, Some(Direction::Down), "a long drag still makes one move");
    assert_eq!(state.present.board[3][3], 2);
    assert_eq!(app(&harness).readout(), "Slid down.");
}

#[test]
fn the_buttons_slide_undo_and_start_over() {
    let mut harness = harness();
    start(&mut harness, ". . . .\n. . . .\n. . . .\n2 . . .");
    harness.get_by_label("Slide up").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().present.board[0][0], 2);
    harness.get_by_label("Undo").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().present.board[3][0], 2);
    let round = app(&harness).state().round;
    harness.get_by_label("New game").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().round, round + 1);
}

#[test]
fn making_1024_offers_to_keep_going() {
    let mut harness = harness();
    start(&mut harness, "512 512 . .\n. . . .\n. . . .\n. . . .");
    harness.key_press(Key::ArrowLeft);
    harness.run_steps(60);
    assert_eq!(app(&harness).state().present.board[0][0], 1024);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().present.direction, Some(Direction::Left), "no moves while the panel is up");
    harness.get_by_label("Keep going").click();
    harness.run_steps(2);
    assert!(app(&harness).state().keep_going);
    harness.key_press(Key::ArrowRight);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().present.direction, Some(Direction::Right));
}

#[test]
fn a_stuck_board_ends_the_game_with_undo_and_new_game() {
    let mut harness = harness();
    start(&mut harness, "2 4 2 4\n4 2 4 2\n8 16 8 16\n32 64 32 .");
    harness.key_press(Key::ArrowRight);
    harness.run_steps(60);
    assert_eq!(app(&harness).readout(), "No moves left.");
    assert_eq!(harness.get_all_by_label("Undo").count(), 2, "the panel has its own Undo");
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "and its own New game");
    harness.get_all_by_label("Undo").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(draw(&app(&harness).state().present.board), draw(&board_from("2 4 2 4\n4 2 4 2\n8 16 8 16\n32 64 32 .")));

    harness.key_press(Key::ArrowRight);
    harness.run_steps(60);
    harness.key_press(Key::Enter);
    harness.run_steps(2);
    assert_eq!(app(&harness).state().present.score, 0);
    assert_eq!(app(&harness).state().present.board.iter().flatten().filter(|&&value| value > 0).count(), 2);
}
