//! Plays the game through its window, without showing it.

use egui_kittest::Harness;
use egui_kittest::kittest::Queryable;
use kit::Window;
use kit::egui::{Event, Key, Modifiers, PointerButton, Pos2, vec2};
use mancala::model::{Board, Level, Player, Sowing};
use mancala::{App, Rules, SOLUTION, game, state};

type Test = Harness<'static, Window<App>>;

fn harness_with(rules: Rules) -> Test {
    kit::storage::use_memory();
    kit::storage::set("mancala.players", 1);
    kit::storage::set("mancala.level", 1);
    Harness::builder().with_size(vec2(1040.0, 760.0)).with_step_dt(1.0 / 60.0).build_eframe(move |cc| {
        kit::ui::setup(&cc.egui_ctx);
        Window(App::new(rules))
    })
}

fn harness() -> Test {
    harness_with(SOLUTION)
}

fn app(harness: &Test) -> &App {
    &harness.state().0
}

fn hover(harness: &mut Test, index: usize) {
    let pos = app(harness).spot_center(index);
    harness.hover_at(pos);
    harness.run_steps(1);
}

fn click_at(harness: &mut Test, pos: Pos2) {
    harness.hover_at(pos);
    harness.run_steps(1);
    for pressed in [true, false] {
        harness.event(Event::PointerButton { pos, button: PointerButton::Primary, pressed, modifiers: Modifiers::NONE });
        harness.run_steps(1);
    }
}

fn click(harness: &mut Test, index: usize) {
    let pos = app(harness).spot_center(index);
    click_at(harness, pos);
}

fn press(harness: &mut Test, key: Key) {
    harness.key_press(key);
    harness.run_steps(1);
}

#[test]
fn pointing_at_a_pit_shows_where_its_stones_go() {
    let mut harness = harness();
    harness.run_steps(2);
    hover(&mut harness, 2);
    let view = app(&harness).view();
    assert_eq!(view.active, Some(2));
    let preview = view.preview.expect("a preview");
    assert_eq!(preview.path, [3, 4, 5, 6]);
    assert!(preview.again);
    hover(&mut harness, 9);
    assert_eq!(app(&harness).view().active, None);
}

#[test]
fn two_players_sow_and_the_turn_passes() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("2").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).current().players, 2);
    click(&mut harness, 2);
    assert_eq!(app(&harness).readout(), "Green sows 4 stones from pit 3…");
    harness.run_steps(120);
    assert_eq!(app(&harness).readout(), "The last stone landed in Green’s store: Green goes again.");
    click(&mut harness, 0);
    harness.run_steps(120);
    assert_eq!(app(&harness).current().game.turn, Player::Purple);
    assert_eq!(app(&harness).readout(), "Purple’s turn.");
    click(&mut harness, 7);
    harness.run_steps(120);
    assert_eq!(app(&harness).current().game.turn, Player::Green);
}

#[test]
fn the_keyboard_moves_between_your_pits_and_sows() {
    let mut harness = harness();
    harness.run_steps(2);
    press(&mut harness, Key::ArrowRight);
    assert_eq!(app(&harness).view().active, Some(0));
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::ArrowRight);
    assert_eq!(app(&harness).view().active, Some(2));
    assert!(app(&harness).readout().starts_with("Pit 3: 4 stones, ending in your store: another turn. "));
    press(&mut harness, Key::End);
    assert_eq!(app(&harness).view().active, Some(5));
    press(&mut harness, Key::Home);
    press(&mut harness, Key::Enter);
    assert_eq!(app(&harness).current().last_move.map(|played| played.pit), Some(0));
}

#[test]
fn the_computer_answers_and_the_game_ends() {
    let mut harness = harness();
    harness.run_steps(2);
    harness.get_by_label("Easy").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).current().level, Level::Easy);
    for _ in 0..400 {
        let view = app(&harness).view();
        if view.over {
            break;
        }
        if view.human_turn.is_some()
            && let Some(&pit) = view.playable.last()
        {
            click(&mut harness, pit);
        }
        harness.run_steps(20);
    }
    // The last move can be long: up to 48 stones, a capture and a sweep.
    harness.run_steps(900);
    let view = app(&harness).view();
    assert!(view.over && view.shown.is_none());
    let board = app(&harness).current().game.board;
    assert_eq!(board[6] + board[13], 48);
    let ending = if game::winner(&board).is_none() { "It’s a draw" } else { "" };
    assert!(app(&harness).readout().starts_with(ending));
    harness.get_by_label("Play again").click();
    harness.run_steps(2);
    assert_eq!(app(&harness).current().game, state::new_game());
}

#[test]
fn a_computer_that_finds_no_pit_says_so() {
    let mut harness = harness_with(Rules { choose_move: |_, _, _| None, ..SOLUTION });
    harness.run_steps(2);
    click(&mut harness, 0);
    harness.run_steps(200);
    assert_eq!(app(&harness).readout(), "The computer can’t decide which pit to sow.");
}

/// What the files in learn/mancala start with.
fn starters() -> Rules {
    Rules {
        pits_of: |_| Vec::new(),
        store_of: |_| 6,
        next_pit: |pit, _| pit,
        sow: |board: Board, pit, player| {
            let mut board = board;
            let store = (STARTERS_STORE)(player);
            board[store] += board[pit];
            board[pit] = 0;
            Sowing { board, last: store }
        },
        is_extra_turn: |_, _| false,
        opposite_pit: |pit| pit,
        capture: |board, _, _| board,
        is_over: |_| false,
        sweep: |board| board,
        winner: |_| None,
        choose_move: |board, player, random| {
            let pits: Vec<usize> = (STARTERS_PITS)(player).into_iter().filter(|&pit| board[pit] > 0).collect();
            pits.get((random * pits.len() as f64) as usize).copied()
        },
    }
}

const STARTERS_STORE: fn(Player) -> usize = |_| 6;
const STARTERS_PITS: fn(Player) -> Vec<usize> = |_| Vec::new();

#[test]
fn the_starters_run_without_crashing() {
    let mut harness = harness_with(starters());
    harness.run_steps(5);
    click(&mut harness, 2);
    press(&mut harness, Key::ArrowRight);
    press(&mut harness, Key::Enter);
    harness.run_steps(60);
    assert_eq!(app(&harness).readout(), "You have no pit you can sow.");
}

/// Each step finished in turn, the ones after it still starters: the game
/// plays a while with no crash.
#[test]
fn every_mix_of_finished_steps_and_starters_runs() {
    for done in 0..=11 {
        let mut rules = starters();
        let finished: [&dyn Fn(&mut Rules); 11] = [
            &|rules| rules.pits_of = SOLUTION.pits_of,
            &|rules| rules.store_of = SOLUTION.store_of,
            &|rules| rules.next_pit = SOLUTION.next_pit,
            &|rules| rules.sow = SOLUTION.sow,
            &|rules| rules.is_extra_turn = SOLUTION.is_extra_turn,
            &|rules| rules.opposite_pit = SOLUTION.opposite_pit,
            &|rules| rules.capture = SOLUTION.capture,
            &|rules| rules.is_over = SOLUTION.is_over,
            &|rules| rules.sweep = SOLUTION.sweep,
            &|rules| rules.winner = SOLUTION.winner,
            &|rules| rules.choose_move = SOLUTION.choose_move,
        ];
        for finish in &finished[..done] {
            finish(&mut rules);
        }
        let mut harness = harness_with(rules);
        harness.run_steps(2);
        for _ in 0..60 {
            let view = app(&harness).view();
            if let Some(&pit) = view.playable.first() {
                hover(&mut harness, pit);
                click(&mut harness, pit);
            }
            harness.run_steps(30);
        }
    }
}
