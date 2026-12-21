//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use fifteen::puzzles::{draw, puzzle_from};
use fifteen::{App, SOLUTION, state};
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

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

#[test]
fn keys_and_clicks_solve_the_puzzle_and_the_result_offers_a_new_game() {
    let mut harness = harness();
    harness.state_mut().0.start_with(3, puzzle_from("1 2 3 4 . 6 7 5 8"));
    harness.run_steps(5);
    harness.key_press(Key::ArrowUp);
    harness.run_steps(2);
    assert_eq!(draw(&app(&harness).state().tiles, 3), "1 2 3\n4 5 6\n7 . 8");

    let pos = app(&harness).center_of(6);
    click(&mut harness, pos);
    assert_eq!(app(&harness).state().moves, 2);
    let pos = app(&harness).center_of(8);
    click(&mut harness, pos);
    assert_eq!(app(&harness).state().tiles, state::solved_tiles(3));
    assert_eq!(app(&harness).state().moves, 4);
    assert_eq!(kit::storage::get("fifteen.best.3"), Some(4));

    harness.run_steps(60);
    assert_eq!(harness.get_all_by_label("New game").count(), 2, "the result panel has its own New game button");
    harness.get_all_by_label("New game").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().moves, 0);
    assert!(app(&harness).state().solved_at.is_none());
}

#[test]
fn a_tile_out_of_line_stays_and_restart_puts_the_tiles_back() {
    let mut harness = harness();
    let start = puzzle_from("1 2 3 4 . 6 7 5 8");
    harness.state_mut().0.start_with(3, start.clone());
    harness.run_steps(5);
    let corner = app(&harness).center_of(0);
    click(&mut harness, corner);
    assert_eq!(app(&harness).state().moves, 0);
    let below = app(&harness).center_of(7);
    click(&mut harness, below);
    assert_eq!(app(&harness).state().moves, 1);

    harness.get_by_label("Restart").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().tiles, start);
    assert_eq!(app(&harness).state().moves, 0);
}

#[test]
fn the_size_buttons_start_a_new_puzzle() {
    let mut harness = harness();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().tiles.len(), 16);
    harness.get_by_label("3 × 3").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().size, 3);
    assert_eq!(app(&harness).state().tiles.len(), 9);
    assert!(app(&harness).state().tiles != state::solved_tiles(3));
}

#[test]
fn the_mouse_shows_what_a_click_would_do_and_the_readout_says_what_it_did() {
    let mut harness = harness();
    harness.state_mut().0.start_with(4, puzzle_from("1 2 3 4 5 6 7 8 9 10 11 12 13 14 15 ."));
    harness.run_steps(5);
    assert_eq!(app(&harness).readout(), "Click a tile or press an arrow key to slide it.");
    let pos = app(&harness).center_of(12);
    harness.hover_at(pos);
    harness.run_steps(2);
    assert_eq!(app(&harness).readout(), "Tiles 15, 14 and 13 slide right.");
    let pos = app(&harness).center_of(0);
    harness.hover_at(pos);
    harness.run_steps(2);
    assert_eq!(app(&harness).readout(), "Tile 1 can’t reach the gap.");
    let pos = app(&harness).center_of(11);
    click(&mut harness, pos);
    assert_eq!(app(&harness).readout(), "Tile 12 slid down.");
    harness.key_press(Key::ArrowUp);
    harness.run_steps(2);
    assert_eq!(app(&harness).readout(), "Tile 12 slid up.");
}
