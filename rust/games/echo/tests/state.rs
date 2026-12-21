//! The game put together from the finished functions, as in the web version's tests.

use echo::model::{FLASH_SECONDS, GameState, Pad, ROUND_PAUSE, START_PAUSE, Status};
use echo::state::{self, advance, is_moving, light, new_game, playback_seconds, press, start_game};
use echo::{Rules, SOLUTION};

const RULES: Rules = SOLUTION;

/// A game showing sequence, at the start of its playback.
fn showing(sequence: &[Pad]) -> GameState {
    GameState { sequence: sequence.to_vec(), status: Status::Showing, clock: 0.0, ..start_game(0, 0) }
}

/// A game waiting for the player to repeat sequence.
fn repeating(sequence: &[Pad]) -> GameState {
    GameState { status: Status::Repeating, ..showing(sequence) }
}

/// Advances in small steps, as the screen would, for seconds.
fn wait(mut state: GameState, seconds: f64) -> GameState {
    let mut left = seconds;
    while left > 1e-9 {
        state = advance(&RULES, &state, left.min(0.01));
        left -= 0.01;
    }
    state
}

/// The pads that light up during the playback, in order.
fn watch(mut state: GameState) -> Vec<Pad> {
    let mut seen = Vec::new();
    let mut last = None;
    while state.status == Status::Showing {
        let lit = light(&RULES, &state);
        if let Some(lit) = lit
            && Some(lit.key) != last
        {
            seen.push(lit.pad);
        }
        last = lit.map(|lit| lit.key);
        state = advance(&RULES, &state, 0.01);
    }
    seen
}

#[test]
fn a_new_game_starts_with_one_random_pad_after_a_short_pause() {
    let state = new_game(&RULES, &start_game(6, 2), 0.6);
    assert_eq!(state.sequence, vec![2]);
    assert_eq!(state.status, Status::Showing);
    assert_eq!(state.clock, -START_PAUSE);
    assert_eq!(state.best, 6);
    assert_eq!(state.game, 3);
    assert_eq!(light(&RULES, &state), None);
}

#[test]
fn the_playback_lights_every_pad_in_turn_the_same_one_twice_too() {
    assert_eq!(watch(showing(&[2, 0, 0, 3])), vec![2, 0, 0, 3]);
}

#[test]
fn the_playback_ends_with_the_players_turn() {
    let state = showing(&[1, 2]);
    let almost = advance(&RULES, &state, playback_seconds(&RULES, &state) - 0.01);
    assert_eq!(almost.status, Status::Showing);
    let done = advance(&RULES, &almost, 0.02);
    assert_eq!(done.status, Status::Repeating);
    assert!(done.presses.is_empty());
}

#[test]
fn the_playback_gets_faster_each_round() {
    assert!((playback_seconds(&RULES, &showing(&[0, 1, 2])) - 3.0 / 2.5).abs() < 1e-9);
    assert!((playback_seconds(&RULES, &showing(&[0; 20])) - 20.0 / 4.0).abs() < 1e-9);
}

#[test]
fn time_is_kept_only_when_something_moves() {
    assert!(is_moving(&showing(&[0])));
    let waiting = repeating(&[0]);
    assert!(!is_moving(&waiting));
    assert_eq!(advance(&RULES, &waiting, 1.0), waiting);
    assert!(!is_moving(&GameState { status: Status::Over, ..waiting }));
}

#[test]
fn a_press_before_the_game_starts_only_plays_the_pad() {
    let state = press(&RULES, &start_game(0, 0), 3, 0.0);
    assert_eq!(state.status, Status::Ready);
    assert!(state.presses.is_empty());
    assert_eq!(light(&RULES, &state).map(|lit| lit.pad), Some(3));
    assert!(is_moving(&state));
    let later = wait(state, FLASH_SECONDS + 0.05);
    assert_eq!(light(&RULES, &later), None);
    assert!(!is_moving(&later));
}

#[test]
fn a_press_does_nothing_during_the_playback() {
    let state = showing(&[0, 1]);
    assert_eq!(press(&RULES, &state, 0, 0.0), state);
}

#[test]
fn right_presses_count() {
    let state = press(&RULES, &repeating(&[2, 1, 3]), 2, 0.0);
    assert_eq!(state.status, Status::Repeating);
    assert_eq!(state.presses, vec![2]);
    assert_eq!(light(&RULES, &state).map(|lit| lit.pad), Some(2));
}

#[test]
fn two_quick_presses_of_one_pad_light_it_anew() {
    let first = press(&RULES, &repeating(&[1, 1, 3]), 1, 0.0);
    let second = press(&RULES, &advance(&RULES, &first, 0.05), 1, 0.0);
    assert_eq!(light(&RULES, &second).map(|lit| lit.pad), Some(1));
    assert_ne!(light(&RULES, &second).map(|lit| lit.key), light(&RULES, &first).map(|lit| lit.key));
}

#[test]
fn the_last_pad_starts_the_next_round_one_pad_longer() {
    let state = GameState { score: 1, ..repeating(&[2, 1]) };
    let state = press(&RULES, &press(&RULES, &state, 2, 0.0), 1, 0.99);
    assert_eq!(state.status, Status::Showing);
    assert_eq!(state.score, 2);
    assert_eq!(state.sequence, vec![2, 1, 3]);
    assert_eq!(state.clock, -ROUND_PAUSE);
    assert_eq!(watch(state), vec![1, 2, 1, 3]);
}

#[test]
fn a_wrong_pad_ends_the_game_and_the_best_score_is_kept() {
    let lose = |score| press(&RULES, &GameState { score, best: 5, presses: vec![2], ..repeating(&[2, 1, 0, 3]) }, 3, 0.0);
    let low = lose(3);
    assert_eq!(low.status, Status::Over);
    assert_eq!(low.presses, vec![2, 3]);
    assert_eq!((low.best, low.is_record), (5, false));
    assert_eq!(light(&RULES, &low), None);
    assert_eq!(state::expected_pad(&low), Some(1));
    assert_eq!((lose(7).best, lose(7).is_record), (7, true));
}

#[test]
fn pause_and_play_the_sequence_again_when_going_on() {
    let state = GameState { presses: vec![0, 1], ..repeating(&[0, 1, 2]) };
    let paused = state::toggle_pause(&state);
    assert_eq!(paused.status, Status::Paused);
    assert!(!is_moving(&paused));
    let resumed = state::toggle_pause(&paused);
    assert_eq!(resumed.status, Status::Showing);
    assert!(resumed.presses.is_empty());
    assert_eq!(resumed.clock, -START_PAUSE);
}

#[test]
fn leaving_the_window_pauses_only_the_playback() {
    assert_eq!(state::pause(&showing(&[0])).status, Status::Paused);
    let state = repeating(&[0]);
    assert_eq!(state::pause(&state), state);
}

#[test]
fn a_new_game_keeps_the_best_score() {
    let over = GameState { status: Status::Over, score: 4, best: 9, ..repeating(&[0, 1]) };
    let next = new_game(&RULES, &over, 0.3);
    assert_eq!(next.status, Status::Showing);
    assert_eq!(next.sequence, vec![1]);
    assert_eq!(next.score, 0);
    assert_eq!(next.best, 9);
}

#[test]
fn a_whole_game_plays_through() {
    let mut state = new_game(&RULES, &start_game(2, 0), 0.0);
    for round in 1..=5 {
        state = wait(state, 10.0);
        assert_eq!(state.status, Status::Repeating);
        for pad in state.sequence.clone() {
            state = press(&RULES, &state, pad, 0.5);
        }
        assert_eq!(state.score, round);
    }
    state = wait(state, 10.0);
    state = press(&RULES, &state, 3, 0.0);
    assert_eq!(state.status, Status::Over);
    assert_eq!(state.best, 5);
    assert!(state.is_record);
}

#[test]
fn a_speed_of_zero_plays_at_one_pad_a_second_instead_of_forever() {
    let stuck = Rules { speed_for: |_| 0.0, ..SOLUTION };
    assert_eq!(playback_seconds(&stuck, &showing(&[0, 1])), 2.0);
}

#[test]
fn a_press_past_the_end_is_wrong_while_rounds_never_end() {
    // A loop that reads sequence[i] for every press, as learners write it.
    fn by_index(sequence: &[Pad], presses: &[Pad]) -> bool {
        for i in 0..presses.len() {
            if presses[i] != sequence[i] {
                return false;
            }
        }
        true
    }
    let rules = Rules { is_round_complete: |_, _| false, is_correct_so_far: by_index, ..SOLUTION };
    let state = press(&rules, &repeating(&[2]), 2, 0.0);
    assert_eq!(state.status, Status::Repeating);
    let state = press(&rules, &state, 2, 0.0);
    assert_eq!(state.status, Status::Over);
    assert_eq!(state::expected_pad(&state), None);
}
