//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use seabattle::app::{CursorLook, Grid};
use seabattle::drawing::cells_of;
use seabattle::model::{Cell, Direction, Level, Phase, Side};
use seabattle::{App, SOLUTION, state};

type Test = Harness<'static, Window<App>>;

fn harness() -> Test {
    kit::storage::use_memory();
    let mut harness = Harness::builder().with_size(vec2(1040.0, 780.0)).with_step_dt(1.0 / 60.0).build_eframe(|cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(SOLUTION))
    });
    harness.run_steps(2);
    harness
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn at(harness: &Test, side: Grid, col: i32, row: i32) -> Pos2 {
    app(harness).cell_center(side, cell(col, row))
}

fn hover(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
}

fn click(harness: &mut Test, pos: Pos2) {
    hover(harness, pos);
    for pressed in [true, false] {
        harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
}

fn press(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

fn readout(harness: &Test) -> String {
    app(harness).readout()
}

#[test]
fn placing_with_the_mouse_shows_where_a_ship_goes() {
    let mut harness = harness();
    assert_eq!(readout(&harness), "Place your carrier (5 squares): pick the square for its left end.");
    let pos = at(&harness, Grid::Own, 7, 2);
    hover(&mut harness, pos);
    assert_eq!(readout(&harness), "The carrier doesn’t fit there: it would stick out of the grid.");
    let pos = at(&harness, Grid::Own, 1, 1);
    click(&mut harness, pos);
    assert_eq!(app(&harness).state().player_fleet.len(), 1);
    assert_eq!(readout(&harness), "Place your cruiser (4 squares): pick the square for its left end.", "no ship on top of the one just placed");
    let pos = at(&harness, Grid::Own, 2, 2);
    hover(&mut harness, pos);
    assert_eq!(readout(&harness), "The cruiser can’t go there: ships can’t touch, not even at a corner.");
    press(&mut harness, Key::R);
    assert_eq!(app(&harness).state().direction, Direction::Down);
    assert_eq!(readout(&harness), "The cruiser can’t go there: ships can’t touch, not even at a corner.");
    let pos = at(&harness, Grid::Own, 8, 4);
    click(&mut harness, pos);
    assert_eq!(app(&harness).state().player_fleet[1].direction, Direction::Down);
    harness.get_by_label("Undo").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().player_fleet.len(), 1);
    harness.get_by_label("Random").click();
    harness.run_steps(2);
    assert_eq!(readout(&harness), "Your fleet is ready. Start the battle, or change it with Random or Undo.");
    harness.get_by_label("Start battle").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().phase, Phase::Battle);
    assert!(readout(&harness).starts_with("The battle is on!"));
}

#[test]
fn the_keyboard_places_and_fires() {
    let mut harness = harness();
    press(&mut harness, Key::ArrowRight);
    assert_eq!(app(&harness).shown_cursor(Grid::Own), Some((cell(4, 4), CursorLook::Anchor)));
    assert_eq!(readout(&harness), "E5: press Enter to place your carrier here, or R to turn it.");
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().player_fleet.len(), 1);
    press(&mut harness, Key::ArrowDown);
    assert_eq!(readout(&harness), "The cruiser can’t go there: ships can’t touch, not even at a corner.");
    harness.get_by_label("Random").click();
    harness.run_steps(2);
    harness.get_by_label("Start battle").click();
    harness.run_steps(2);
    press(&mut harness, Key::ArrowUp);
    assert_eq!(app(&harness).shown_cursor(Grid::Target), Some((cell(4, 4), CursorLook::Aim)));
    press(&mut harness, Key::Space);
    assert_eq!(app(&harness).state().player_shots, vec![cell(4, 4)]);
    harness.run_steps(50);
    assert_eq!(app(&harness).state().computer_shots.len(), 1);
    assert_eq!(app(&harness).shown_cursor(Grid::Target), Some((cell(4, 4), CursorLook::Taken)));
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().player_shots.len(), 1, "not twice at a square");
    press(&mut harness, Key::ArrowLeft);
    assert!(readout(&harness).starts_with("Aiming at D5. You fired at E5"), "{}", readout(&harness));
}

#[test]
fn a_whole_game_against_the_computer() {
    let mut harness = harness();
    harness.get_by_label("Easy").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Easy);
    assert_eq!(kit::storage::get("seabattle.level"), Some(0));
    harness.get_by_label("Random").click();
    harness.run_steps(2);
    harness.get_by_label("Start battle").click();
    harness.run_steps(2);
    let targets: Vec<Cell> = app(&harness).state().computer_fleet.iter().flat_map(cells_of).collect();
    for (index, target) in targets.iter().enumerate() {
        let pos = at(&harness, Grid::Target, target.col, target.row);
        click(&mut harness, pos);
        assert_eq!(app(&harness).state().player_shots.len(), index + 1);
        if index == 0 {
            assert!(readout(&harness).ends_with("The computer is aiming…"), "{}", readout(&harness));
        }
        harness.run_steps(45);
        if state::winner_of(&SOLUTION, app(&harness).state()).is_some() {
            break;
        }
    }
    assert_eq!(state::winner_of(&SOLUTION, app(&harness).state()), Some(Side::Player));
    assert!(readout(&harness).ends_with("That was their last ship."), "{}", readout(&harness));
    assert_eq!(kit::storage::get("seabattle.tally.easy.wins"), Some(1));
    harness.run_steps(30);
    assert!(app(&harness).result_shows());
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().phase, Phase::Placing);
    assert_eq!(app(&harness).state().tally[0].wins, 1);
}
