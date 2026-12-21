//! The game as the window plays it, on the finished functions.

use mancala::drawing::{board_from, draw_board, pit_numbers};
use mancala::model::{Frame, FrameKind, GameState, Level, Match, Move, Player};
use mancala::state::{self, computer_move, frame_duration, sow_pit, start_board, tick};
use mancala::{SOLUTION, describe, game, layout, saved};

fn total(board: &[u32; 14]) -> u32 {
    board.iter().sum()
}

/// A match on board, with turn to play and nothing being shown.
fn match_on(drawing: &str, turn: Player) -> Match {
    Match { game: GameState { board: board_from(drawing), turn }, ..state::start_match(2, Level::Easy) }
}

fn start() -> Match {
    Match { game: state::new_game(), ..state::start_match(2, Level::Easy) }
}

/// The same numbers every time, from a seed.
fn seeded(seed: u64) -> impl FnMut() -> f64 {
    let mut state = seed;
    move || {
        state = (state * 1103515245 + 12345) % 2147483648;
        state as f64 / 2147483648.0
    }
}

#[test]
fn the_start_board_has_4_stones_in_every_pit_and_empty_stores() {
    assert_eq!(draw_board(&start_board(), None), draw_board(&board_from("4 4 4 4 4 4\n0 0\n4 4 4 4 4 4"), None));
    assert_eq!(total(&start_board()), 48);
    assert_eq!(state::new_game().turn, Player::Green);
}

#[test]
fn sowing_into_the_store_gives_another_turn() {
    let after = sow_pit(&SOLUTION, &start(), 2, false);
    assert_eq!(after.game.board, board_from("4 4 4 4 4 4\n0 1\n4 4 0 5 5 5"));
    assert_eq!(after.game.turn, Player::Green);
    let played = Move { player: Player::Green, pit: 2, stones: 4, last: 6, again: true, captured: 0, swept: 0 };
    assert_eq!(after.last_move, Some(played));
    assert!(after.frames.is_empty());
}

#[test]
fn otherwise_the_turn_passes() {
    let after = sow_pit(&SOLUTION, &start(), 0, false);
    assert_eq!(after.game.turn, Player::Purple);
    assert_eq!(after.last_move.unwrap().last, 4);
}

#[test]
fn the_stones_are_picked_up_then_dropped_one_at_a_time() {
    let after = sow_pit(&SOLUTION, &start(), 3, true);
    let kinds: Vec<FrameKind> = after.frames.iter().map(|frame| frame.kind).collect();
    assert_eq!(kinds, [FrameKind::Pick, FrameKind::Drop, FrameKind::Drop, FrameKind::Drop, FrameKind::Drop]);
    assert_eq!(after.frames.iter().map(|frame| frame.hand).collect::<Vec<_>>(), [3, 4, 5, 6, 7]);
    assert_eq!(after.frames.iter().map(|frame| frame.holding).collect::<Vec<_>>(), [4, 3, 2, 1, 0]);
    assert_eq!(after.frames[0].board[3], 0);
    assert_eq!(after.frames.last().unwrap().board, after.game.board);
    assert_eq!(after.frame, 0);
}

#[test]
fn a_move_waits_until_the_one_before_it_has_been_shown() {
    let mut current = sow_pit(&SOLUTION, &start(), 2, true);
    assert_eq!(sow_pit(&SOLUTION, &current, 3, true), current);
    for _ in 0..current.frames.len() {
        current = tick(&current);
    }
    assert_eq!(current.frame, current.frames.len());
    assert_eq!(tick(&current), current);
    let after = sow_pit(&SOLUTION, &current, 3, true);
    assert_ne!(after, current);
    assert_eq!(after.frame, 0);
}

#[test]
fn empty_pits_the_other_players_pits_and_stores_do_nothing() {
    let current = match_on("4 4 4 4 4 4\n0 1\n4 4 0 5 5 5", Player::Green);
    for pit in [2, 6, 7, 12, 13, 14, 99] {
        assert_eq!(sow_pit(&SOLUTION, &current, pit, false), current, "pit {pit}");
    }
}

#[test]
fn a_capture_takes_the_stones_across_and_is_shown() {
    // 2 stones go to pits 1 and 2: pit 2 had 4, so no capture.
    let none = sow_pit(&SOLUTION, &match_on("3 1 5 2 4 4\n0 0\n2 0 4 4 4 3", Player::Green), 0, true);
    assert_eq!(none.last_move.unwrap().captured, 0);
    let after = sow_pit(&SOLUTION, &match_on("3 1 5 2 4 4\n0 0\n1 0 4 4 4 3", Player::Green), 0, true);
    assert_eq!(after.game.board, board_from("3 0 5 2 4 4\n0 2\n0 0 4 4 4 3"));
    assert_eq!(after.last_move.unwrap().captured, 2);
    assert_eq!(after.game.turn, Player::Purple);
    let last: &Frame = after.frames.last().unwrap();
    assert_eq!(last.kind, FrameKind::Capture);
    assert_eq!(last.taken, [1, 11]);
}

#[test]
fn the_game_ends_when_a_side_is_empty_and_the_rest_is_swept() {
    let after = sow_pit(&SOLUTION, &match_on("1 0 2 0 3 0\n20 21\n0 0 0 0 0 1", Player::Green), 5, true);
    assert_eq!(after.game.board, board_from("0 0 0 0 0 0\n26 22\n0 0 0 0 0 0"));
    assert!(game::is_over(&after.game.board));
    let played = after.last_move.unwrap();
    assert!(!played.again);
    assert_eq!(played.swept, 6);
    assert_eq!(after.frames.last().unwrap().kind, FrameKind::Sweep);
    assert_eq!(game::winner(&after.game.board), Some(Player::Purple));
}

#[test]
fn new_options_start_again() {
    let played = sow_pit(&SOLUTION, &start(), 0, false);
    let fresh = state::choose_level(&state::choose_players(&played, 1), Level::Medium);
    assert_eq!((fresh.players, fresh.level, fresh.last_move), (1, Level::Medium, None));
    assert_eq!(fresh.game, state::new_game());
    assert_eq!(state::new_match(&played).game, state::new_game());
}

#[test]
fn frames_are_quicker_when_there_are_many_stones() {
    let drop = Frame { kind: FrameKind::Drop, board: [0; 14], hand: 0, holding: 0, taken: Vec::new() };
    let millis = |stones| (frame_duration(&drop, stones) * 1000.0).round() as u32;
    assert_eq!([millis(4), millis(20), millis(48), millis(16)], [260, 130, 90, 163]);
}

const COMPUTER_BOARD: &str = "0 5 3 0 0 2\n9 11\n3 2 4 6 1 2";

#[test]
fn easy_picks_any_pit_with_stones() {
    let board = board_from(COMPUTER_BOARD);
    let mut picks: Vec<usize> =
        [0.0, 0.2, 0.4, 0.6, 0.8, 0.99].iter().filter_map(|&random| computer_move(&SOLUTION, &board, Player::Purple, Level::Easy, random)).collect();
    picks.sort();
    picks.dedup();
    assert_eq!(picks, [7, 10, 11]);
}

#[test]
fn medium_goes_for_another_turn() {
    let board = board_from(COMPUTER_BOARD);
    for random in [0.0, 0.5, 0.99] {
        assert_eq!(computer_move(&SOLUTION, &board, Player::Purple, Level::Medium, random), Some(10));
    }
}

#[test]
fn no_move_on_a_side_without_stones() {
    let empty = board_from("0 0 0 0 0 0\n20 20\n1 1 1 1 1 3");
    assert_eq!(computer_move(&SOLUTION, &empty, Player::Purple, Level::Easy, 0.5), None);
    assert_eq!(computer_move(&SOLUTION, &empty, Player::Purple, Level::Medium, 0.5), None);
}

#[test]
fn whole_games_end_with_every_stone_in_a_store() {
    for seed in 1..=5 {
        let mut random = seeded(seed);
        let mut current = state::new_game();
        let mut moves = 0;
        while !game::is_over(&current.board) && moves < 500 {
            let level = if current.turn == Player::Green { Level::Easy } else { Level::Medium };
            let pit = computer_move(&SOLUTION, &current.board, current.turn, level, random()).expect("a pit to sow");
            let (next, _, frames) = state::play_move(&SOLUTION, &current, pit);
            assert_eq!(total(&next.board), 48);
            assert_eq!(frames.last().unwrap().board, next.board);
            current = next;
            moves += 1;
        }
        assert!(game::is_over(&current.board));
        assert_eq!(current.board[6] + current.board[13], 48);
    }
}

#[test]
fn board_from_and_draw_board_read_each_other() {
    assert_eq!(board_from(&pit_numbers()), std::array::from_fn(|index| index as u32));
    assert!(draw_board(&start_board(), Some(2)).contains("[ 4]"));
}

#[test]
fn the_layout_finds_the_pit_under_a_point() {
    for index in 0..14 {
        let expected = if layout::is_store(index) { None } else { Some(index) };
        assert_eq!(layout::pit_at(layout::center_of(index)), expected, "{index}");
    }
    assert_eq!(layout::pit_at(kit::egui::pos2(50.0, 82.0)), None);
    assert_eq!(layout::pit_at(kit::egui::pos2(150.0, 300.0)), None);
    assert_eq!(layout::stones_of(48, 6).len(), 48);
}

#[test]
fn words() {
    assert_eq!([0, 5, 7, 12].map(describe::pit_number), [1, 6, 1, 6]);
    assert_eq!(describe::stone_count(1), "1 stone");
    assert_eq!(describe::stone_count(4), "4 stones");
}

#[test]
fn saved_options() {
    kit::storage::use_memory();
    assert_eq!(saved::load_options(), (1, Level::Medium));
    kit::storage::set("mancala.players", 2);
    kit::storage::set("mancala.level", 7);
    assert_eq!(saved::load_options(), (2, Level::Medium));
    saved::save_options(2, Level::Easy);
    assert_eq!(saved::load_options(), (2, Level::Easy));
}
