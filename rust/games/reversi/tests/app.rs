//! Plays the game through its window, without showing it, on the finished functions.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use reversi::drawing::board_from;
use reversi::model::{Cell, GameState, Level, Player};
use reversi::{App, Rules, SOLUTION, game, saved, state};

type Test = Harness<'static, Window<App>>;

fn harness_with(rules: Rules, start: Option<GameState>) -> Test {
    kit::storage::use_memory();
    kit::storage::set("reversi.players", 1);
    kit::storage::set("reversi.level", 1);
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        kit::ui::setup(&cc.egui_ctx);
        let mut app = App::new(rules);
        if let Some(start) = start.clone() {
            app.set_state(start);
        }
        Window(app)
    })
}

fn harness() -> Test {
    harness_with(SOLUTION, None)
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

fn click_cell(harness: &mut Test, cell: Cell) {
    let pos = app(harness).square_rect(cell).center();
    click(harness, pos);
}

fn press(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

#[test]
fn two_players_play_a_whole_game_with_the_mouse() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().players, 2);
    assert_eq!(app(&harness).readout(), "Yellow goes first. The dots show where you can play.");
    click_cell(&mut harness, Cell { col: 2, row: 3 });
    assert_eq!(app(&harness).readout(), "Yellow flipped 1 disc. Purple’s turn.");

    let mut random = kit::Random::seeded(5);
    while let Some(turn) = app(&harness).state().turn {
        let moves = game::legal_moves(&app(&harness).state().board, turn);
        let cell = moves[(random.next_f64() * moves.len() as f64) as usize];
        click_cell(&mut harness, cell);
    }
    let counts = game::count_discs(&app(&harness).state().board);
    assert!(app(&harness).readout().contains(&format!("{} to {}", counts.yellow, counts.purple)), "{}", app(&harness).readout());
    harness.run_steps(70);
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board, state::start_board());
    assert_eq!(saved::load_options(), (2, Level::Medium));
}

#[test]
fn the_keyboard_cursor_starts_on_the_first_move_and_moves() {
    let mut harness = harness();
    harness.run_steps(2);
    press(&mut harness, Key::ArrowRight);
    assert_eq!(app(&harness).cursor(), Some(Cell { col: 3, row: 2 }));
    assert!(app(&harness).readout().starts_with("Row 3, column 4: flips 1 disc. "), "{}", app(&harness).readout());
    press(&mut harness, Key::ArrowDown);
    assert_eq!(app(&harness).cursor(), Some(Cell { col: 3, row: 3 }));
    assert!(app(&harness).readout().starts_with("Row 4, column 4: purple disc. "), "{}", app(&harness).readout());
    press(&mut harness, Key::ArrowUp);
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().board[2][3], Some(Player::Yellow));
    for _ in 0..8 {
        press(&mut harness, Key::ArrowUp);
    }
    assert_eq!(app(&harness).cursor(), Some(Cell { col: 3, row: 0 }));
}

#[test]
fn the_computer_answers_after_a_moment() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Hard").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Hard);
    click_cell(&mut harness, Cell { col: 2, row: 3 });
    assert_eq!(app(&harness).state().turn, Some(Player::Purple));
    assert_eq!(app(&harness).readout(), "You flipped 1 disc. The computer is thinking…");
    harness.run_steps(50);
    assert_eq!(app(&harness).state().turn, Some(Player::Yellow));
    assert_eq!(app(&harness).state().last_move.as_ref().map(|last| last.player), Some(Player::Purple));
    assert_eq!(app(&harness).readout(), "The computer flipped 1 disc. Your turn.");
}

#[test]
fn level_buttons_do_nothing_with_two_players() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    harness.get_by_label("Easy").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Medium);
}

#[test]
fn a_computer_without_a_move_says_so_when_nobody_passes_yet() {
    let always_other: fn(&reversi::model::Board, Player) -> Option<Player> = |_, player| Some(state::other_player(player));
    let rules = Rules { next_player: always_other, ..SOLUTION };
    let board = board_from(
        "
        . P Y . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . .
        . . . . . . . P
        . . . . . . . Y
        ",
    );
    let mut harness = harness_with(rules, Some(GameState { board, ..state::start_game(1, Level::Medium) }));
    harness.run_steps(2);
    click_cell(&mut harness, Cell { col: 0, row: 0 });
    harness.run_steps(50);
    assert_eq!(app(&harness).readout(), "You flipped 1 disc. The computer has no move.");
}
