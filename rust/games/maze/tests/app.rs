//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use maze::mazes::winding_maze;
use maze::model::{Cell, Direction, GameState, START, Status};
use maze::{App, SOLUTION, game, state};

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

fn key(harness: &mut Test, key: Key, pressed: bool) {
    harness.event(Event::Key { key, physical_key: Some(key), pressed, repeat: false, modifiers: Modifiers::NONE });
}

fn tap(harness: &mut Test, which: Key) {
    key(harness, which, true);
    harness.run_steps(1);
    key(harness, which, false);
    harness.run_steps(1);
}

#[test]
fn a_whole_round_with_the_mouse_and_the_keyboard() {
    let mut harness = harness();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Carving);
    // Space skips the carving.
    tap(&mut harness, Key::Space);
    assert_eq!(app(&harness).state().status, Status::Ready);

    // A click on a square further away only bumps; one next to you steps there.
    let squares = app(&harness).state().size.squares() as i32;
    let way = game::shortest_way(&app(&harness).state().maze, START, Cell { col: squares - 1, row: squares - 1 });
    let far = app(&harness).cell_center(Cell { col: 5, row: 5 });
    click(&mut harness, far);
    assert_eq!(app(&harness).state().player, START);
    let first = app(&harness).cell_center(way[1]);
    click(&mut harness, first);
    assert_eq!(app(&harness).state().player, way[1]);

    // The rest with the keys, arrows and W A S D in turn.
    for (index, next) in way.iter().enumerate().skip(2) {
        let direction = game::direction_to(app(&harness).state().player, *next).unwrap();
        let keys = if index % 2 == 0 {
            [Key::ArrowUp, Key::ArrowRight, Key::ArrowDown, Key::ArrowLeft]
        } else {
            [Key::W, Key::D, Key::S, Key::A]
        };
        let which = keys[[Direction::Up, Direction::Right, Direction::Down, Direction::Left].iter().position(|each| *each == direction).unwrap()];
        tap(&mut harness, which);
    }
    let state = app(&harness).state();
    assert_eq!(state.status, Status::Won);
    assert_eq!(state.steps as usize, way.len() - 1);
    assert!(state.is_record);
    assert_eq!(kit::storage::get("maze.best.small"), Some((state.seconds * 10.0).round() as i64));

    harness.run_steps(40);
    assert_eq!(harness.get_all_by_label("New maze").count(), 2, "the result panel has its own New maze button");
    harness.get_all_by_label("New maze").last().unwrap().click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().status, Status::Carving);
    assert_eq!(app(&harness).state().round, 1);
}

#[test]
fn holding_an_arrow_key_keeps_walking_until_it_goes_up() {
    let mut harness = harness();
    harness.run_steps(2);
    let ready = GameState { maze: winding_maze(8), ..state::skip(app(&harness).state()) };
    harness.state_mut().0.set_state(ready);
    harness.run_steps(1);
    key(&mut harness, Key::ArrowRight, true);
    harness.run_steps(1);
    assert_eq!(app(&harness).state().player, Cell { col: 1, row: 0 });
    // The keyboard's own repeats don't add steps.
    for _ in 0..5 {
        harness.event(Event::Key { key: Key::ArrowRight, physical_key: Some(Key::ArrowRight), pressed: true, repeat: true, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().player, Cell { col: 1, row: 0 });
    harness.run_steps(30);
    let walked = app(&harness).state().player;
    assert!(walked.col > 3, "walked to {walked:?}");
    key(&mut harness, Key::ArrowRight, false);
    harness.run_steps(30);
    assert_eq!(app(&harness).state().player, walked);
}

#[test]
fn show_way_shows_the_steps_to_the_exit_and_a_drag_walks() {
    let mut harness = harness();
    harness.run_steps(2);
    let ready = GameState { maze: winding_maze(8), ..state::skip(app(&harness).state()) };
    harness.state_mut().0.set_state(ready);
    harness.run_steps(1);
    harness.get_by_label("Show way").click();
    harness.run_steps(2);
    assert!(app(&harness).state().show_way);
    assert!(app(&harness).state().helped);

    // A drag to the right walks a square for about every square it moves.
    let from = app(&harness).cell_center(START);
    let to = app(&harness).cell_center(Cell { col: 3, row: 0 });
    harness.hover_at(from);
    harness.run_steps(1);
    harness.event(Event::PointerButton { pos: from, button: PointerButton::Primary, pressed: true, modifiers: Modifiers::NONE });
    harness.run_steps(1);
    for step in 1..=10 {
        harness.hover_at(from + (to - from) * step as f32 / 10.0);
        harness.run_steps(1);
    }
    harness.event(Event::PointerButton { pos: to, button: PointerButton::Primary, pressed: false, modifiers: Modifiers::NONE });
    harness.run_steps(1);
    assert!(app(&harness).state().player.col >= 3, "dragged to {:?}", app(&harness).state().player);
}
