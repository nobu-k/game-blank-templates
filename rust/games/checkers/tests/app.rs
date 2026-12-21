//! Plays the game through its window, without showing it, on the finished functions.

use checkers::drawing::board_from;
use checkers::model::{Board, Cell, DRAW_TURNS, GameState, Level, Move, PieceCounts, Player};
use checkers::{App, Rules, SOLUTION, game, saved, state};
use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};

type Test = Harness<'static, Window<App>>;

fn harness_with(rules: Rules, start: Option<fn(GameState) -> GameState>) -> Test {
    kit::storage::use_memory();
    kit::storage::set("checkers.players", 1);
    kit::storage::set("checkers.level", 0);
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        kit::ui::setup(&cc.egui_ctx);
        let mut app = App::new(rules);
        if let Some(start) = start {
            app.set_state(start(*app.state()));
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

fn at(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

fn button(harness: &mut Test, pos: Pos2, pressed: bool) {
    harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
    harness.run_steps(1);
}

fn click(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    button(harness, pos, true);
    button(harness, pos, false);
}

fn middle(harness: &Test, cell: Cell) -> Pos2 {
    app(harness).square_rect(cell).center()
}

fn click_cell(harness: &mut Test, cell: Cell) {
    let pos = middle(harness, cell);
    click(harness, pos);
}

fn press(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

fn readout(harness: &Test) -> String {
    app(harness).readout()
}

#[test]
fn two_players_play_a_whole_game_with_the_mouse() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().players, 2);
    assert_eq!(readout(&harness), "Yellow goes first.");
    click_cell(&mut harness, at(2, 5));
    assert_eq!(readout(&harness), "Click a marked square, or drag the piece there. Yellow goes first.");
    click_cell(&mut harness, at(3, 4));
    assert_eq!(readout(&harness), "Yellow moved. Blue’s turn.");

    let mut random = kit::Random::seeded(5);
    let mut turns = 0;
    while !state::is_over(&SOLUTION, app(&harness).state()) {
        turns += 1;
        assert!(turns < 1000, "the game never ends");
        let moves = state::current_moves(&SOLUTION, app(&harness).state());
        let chosen = moves[(random.next_f64() * moves.len() as f64) as usize];
        if app(&harness).state().picked != Some(chosen.from) {
            click_cell(&mut harness, chosen.from);
        }
        click_cell(&mut harness, chosen.to);
    }
    assert!(readout(&harness).contains("wins") || readout(&harness).starts_with("It’s a draw"), "{}", readout(&harness));
    harness.run_steps(70);
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().board, game::start_board());
    assert_eq!(saved::load_options(), (2, Level::Easy));
}

#[test]
fn a_piece_can_be_dragged_and_slides_back_from_where_it_cant_go() {
    let mut harness = harness();
    harness.run_steps(2);
    let start = middle(&harness, at(2, 5));
    harness.hover_at(start);
    harness.run_steps(1);
    button(&mut harness, start, true);
    for step in 1..=5 {
        harness.hover_at(start + vec2(step as f32 * 4.0, step as f32 * -4.0));
        harness.run_steps(1);
    }
    assert_eq!(app(&harness).state().picked, Some(at(2, 5)));
    assert!(app(&harness).is_dragging());
    let wrong = middle(&harness, at(2, 3));
    harness.hover_at(wrong);
    harness.run_steps(1);
    button(&mut harness, wrong, false);
    assert_eq!(app(&harness).state().last_move, None);
    assert!(!app(&harness).is_dragging());

    harness.hover_at(start);
    harness.run_steps(1);
    button(&mut harness, start, true);
    let target = middle(&harness, at(1, 4));
    harness.hover_at(target);
    harness.run_steps(1);
    assert!(readout(&harness).starts_with("Move to row 5, column 2. "), "{}", readout(&harness));
    button(&mut harness, target, false);
    assert_eq!(app(&harness).state().last_move.map(|last| last.mv), Some(Move { from: at(2, 5), to: at(1, 4), captured: None }));
    assert_eq!(readout(&harness), "You moved. The computer is thinking…");
}

#[test]
fn the_keyboard_cursor_picks_up_and_moves_a_piece() {
    let mut harness = harness();
    harness.run_steps(2);
    press(&mut harness, Key::ArrowRight);
    assert_eq!(app(&harness).cursor(), Some(at(0, 5)));
    assert!(readout(&harness).starts_with("Row 6, column 1: a yellow piece. "), "{}", readout(&harness));
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().picked, Some(at(0, 5)));
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::ArrowUp);
    assert!(readout(&harness).starts_with("Row 5, column 2: move here. "), "{}", readout(&harness));
    press(&mut harness, Key::Escape);
    assert_eq!(app(&harness).state().picked, None);
    press(&mut harness, Key::ArrowDown);
    press(&mut harness, Key::ArrowLeft);
    press(&mut harness, Key::Space);
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::ArrowUp);
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().last_move.map(|last| last.mv), Some(Move { from: at(0, 5), to: at(1, 4), captured: None }));
    for _ in 0..10 {
        press(&mut harness, Key::ArrowUp);
    }
    assert_eq!(app(&harness).cursor(), Some(at(1, 0)));
}

#[test]
fn the_computer_answers_after_a_moment_and_jumps_on() {
    fn setup(start: GameState) -> GameState {
        let board = board_from(
            "
            . . . . . . . .
            . . . . . . . .
            . . . b . . . .
            . . . . . . . .
            . . . . . y . .
            . . . . . . y .
            . . . . . . . .
            y . . . . . . .
            ",
        );
        GameState { board, ..start }
    }
    let mut harness = harness_with(SOLUTION, Some(setup));
    harness.run_steps(2);
    harness.get_by_label("Medium").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Medium);
    let start = *app(&harness).state();
    harness.state_mut().0.set_state(setup(start));
    harness.run_steps(1);
    click_cell(&mut harness, at(5, 4));
    click_cell(&mut harness, at(4, 3));
    assert_eq!(readout(&harness), "You moved. The computer is thinking…");
    harness.run_steps(50);
    assert_eq!(app(&harness).state().chain, Some(at(5, 4)));
    assert_eq!(readout(&harness), "The computer took a yellow piece. It jumps on…");
    harness.run_steps(50);
    assert_eq!(app(&harness).state().turn, Player::Yellow);
    assert_eq!(readout(&harness), "The computer took a yellow piece. Your turn.");
    assert_eq!(game::count_pieces(&app(&harness).state().board), PieceCounts { yellow: 1, blue: 1 });
}

#[test]
fn the_text_counts_down_to_a_draw_and_then_calls_it() {
    fn setup(start: GameState) -> GameState {
        let board = board_from(
            "
            . . . . . . . B
            . . . . . . . .
            . . . . . . . .
            . . . . . . . .
            . . . . . . . .
            . . . . . . . .
            . . . . . . . .
            Y . . . . . . .
            ",
        );
        GameState { players: 2, board, quiet_turns: DRAW_TURNS - 11, ..start }
    }
    let mut harness = harness_with(SOLUTION, Some(setup));
    harness.run_steps(2);
    click_cell(&mut harness, at(0, 7));
    click_cell(&mut harness, at(1, 6));
    assert_eq!(readout(&harness), "Yellow moved. Blue’s turn. A draw in 10 turns without a capture.");
    let current = *app(&harness).state();
    harness.state_mut().0.set_state(GameState { quiet_turns: DRAW_TURNS, ..current });
    harness.run_steps(60);
    assert_eq!(readout(&harness), "It’s a draw. 40 turns without a capture, with only kings moving.");
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).state().board, game::start_board());
}

#[test]
fn level_buttons_do_nothing_with_two_players() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    harness.get_by_label("Medium").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).state().level, Level::Easy);
}

#[test]
fn a_computer_without_a_move_says_so() {
    let nothing: fn(&Board, Player, f64) -> Option<Move> = |_, _, _| None;
    let mut harness = harness_with(Rules { choose_move: nothing, ..SOLUTION }, None);
    harness.run_steps(2);
    harness.get_by_label("Medium").click();
    harness.run_steps(2);
    click_cell(&mut harness, at(2, 5));
    click_cell(&mut harness, at(3, 4));
    harness.run_steps(50);
    assert_eq!(readout(&harness), "You moved. The computer can’t find a move.");
}

#[test]
fn the_game_runs_on_functions_that_do_nothing_yet() {
    let rules = Rules {
        is_dark_square: |_| false,
        start_board: || [[None; 8]; 8],
        piece_at: |_, _| None,
        forward_directions: |_| Vec::new(),
        simple_moves: |_, _| Vec::new(),
        jumps_from: |_, _| Vec::new(),
        apply_move: |board, _| board,
        legal_moves: |_, _| Vec::new(),
        winner: |_, _| None,
        count_pieces: |_| PieceCounts::default(),
        choose_move: |_, _, _| None,
    };
    let mut harness = harness_with(rules, None);
    harness.run_steps(3);
    assert_eq!(readout(&harness), "You have no move.");
    click_cell(&mut harness, at(2, 5));
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::Enter);
    press(&mut harness, Key::Escape);
    harness.run_steps(50);
    assert_eq!(app(&harness).state().last_move, None);
}
