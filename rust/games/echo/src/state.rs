//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the
//! table of step functions. The game is one GameState, moved on by advance()
//! with the seconds that passed: no timers start or stop anything.

use crate::Rules;
use crate::model::{FLASH_SECONDS, Flash, GameState, Pad, ROUND_PAUSE, START_PAUSE, Status};

/// What lit a pad, so a pad that lights up anew can be told apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LightKey {
    /// The press with this number.
    Press(u32),
    /// A turn in the playback of a game's round.
    Turn { game: u32, round: usize, turn: i64 },
}

/// The pad that is lit now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Light {
    pub pad: Pad,
    pub key: LightKey,
}

/// A game that waits for Start.
pub fn start_game(best: u32, game: u32) -> GameState {
    GameState {
        sequence: Vec::new(),
        presses: Vec::new(),
        status: Status::Ready,
        clock: 0.0,
        flash: None,
        score: 0,
        best,
        is_record: false,
        press_count: 0,
        game,
    }
}

/// A new game, about to show its first pad. random picks the pad.
pub fn new_game(rules: &Rules, state: &GameState, random: f64) -> GameState {
    GameState {
        sequence: (rules.extend_sequence)(Vec::new(), random),
        status: Status::Showing,
        clock: -START_PAUSE,
        ..start_game(state.best, state.game + 1)
    }
}

/// Pads a second in this round's playback.
pub fn playback_speed(rules: &Rules, state: &GameState) -> f64 {
    // Round 0 can only come from an extend_sequence that adds nothing.
    let speed = (rules.speed_for)(state.sequence.len().max(1));
    // Anything but a number above 0 would make the playback last forever.
    if speed > 0.0 && speed.is_finite() { speed } else { 1.0 }
}

/// How long this round's playback lasts, in seconds.
pub fn playback_seconds(rules: &Rules, state: &GameState) -> f64 {
    state.sequence.len() as f64 / playback_speed(rules, state)
}

/// The pad that is lit now, if any.
pub fn light(rules: &Rules, state: &GameState) -> Option<Light> {
    if matches!(state.status, Status::Paused | Status::Over) {
        return None;
    }
    if let Some(flash) = state.flash {
        return Some(Light { pad: flash.pad, key: LightKey::Press(state.press_count) });
    }
    if state.status != Status::Showing || state.clock < 0.0 {
        return None;
    }
    let speed = playback_speed(rules, state);
    let pad = (rules.lit_pad_at)(&state.sequence, state.clock, speed)?;
    let turn = (state.clock * speed).floor() as i64;
    Some(Light { pad, key: LightKey::Turn { game: state.game, round: state.sequence.len(), turn } })
}

/// Whether time changes anything now, so the clock has to keep going.
pub fn is_moving(state: &GameState) -> bool {
    match state.status {
        Status::Paused | Status::Over => false,
        Status::Showing => true,
        Status::Ready | Status::Repeating => state.flash.is_some(),
    }
}

/// The pad that should have been pressed instead of the last one.
pub fn expected_pad(state: &GameState) -> Option<Pad> {
    let place = state.presses.len().checked_sub(1)?;
    state.sequence.get(place).copied()
}

fn end_game(rules: &Rules, state: GameState) -> GameState {
    let best = (rules.best_after)(state.best, state.score);
    GameState { status: Status::Over, flash: None, is_record: best > state.best, best, ..state }
}

/// rules.is_correct_so_far, for a press past the end of the sequence too.
/// Such a press is never right, but a loop that reads sequence[i] for each
/// press would panic there. (That only happens while is_round_complete
/// still never ends a round.)
fn is_correct(rules: &Rules, sequence: &[Pad], presses: &[Pad]) -> bool {
    if presses.len() > sequence.len() {
        return kit::checks::catch_quietly(|| (rules.is_correct_so_far)(sequence, presses)).unwrap_or(false);
    }
    (rules.is_correct_so_far)(sequence, presses)
}

/// Presses pad. While the game waits for Start, that only plays the pad.
/// During the player's turn, a wrong pad ends the game, and the last right
/// one starts the next round, with one more pad, picked by random.
pub fn press(rules: &Rules, state: &GameState, pad: Pad, random: f64) -> GameState {
    if !matches!(state.status, Status::Ready | Status::Repeating) {
        return state.clone();
    }
    let pressed =
        GameState { flash: Some(Flash { pad, seconds: FLASH_SECONDS }), press_count: state.press_count + 1, ..state.clone() };
    if state.status == Status::Ready {
        return pressed;
    }

    let mut presses = state.presses.clone();
    presses.push(pad);
    if !is_correct(rules, &state.sequence, &presses) {
        return end_game(rules, GameState { presses, ..pressed });
    }
    if !(rules.is_round_complete)(&state.sequence, &presses) {
        return GameState { presses, ..pressed };
    }
    GameState {
        presses,
        score: state.sequence.len() as u32,
        sequence: (rules.extend_sequence)(state.sequence.clone(), random),
        status: Status::Showing,
        clock: -ROUND_PAUSE,
        ..pressed
    }
}

/// The game seconds later: the playback goes on, and presses fade.
pub fn advance(rules: &Rules, state: &GameState, seconds: f64) -> GameState {
    let mut next = state.clone();
    if !is_moving(state) {
        return next;
    }
    if let Some(flash) = state.flash {
        let left = flash.seconds - seconds;
        next.flash = (left > 0.0).then_some(Flash { seconds: left, ..flash });
    }
    if state.status == Status::Showing {
        let clock = state.clock + seconds;
        if clock >= playback_seconds(rules, state) {
            next.status = Status::Repeating;
            next.presses = Vec::new();
            next.clock = 0.0;
        } else {
            next.clock = clock;
        }
    }
    next
}

/// Pauses the playback or the player's turn, or goes on after a pause.
pub fn toggle_pause(state: &GameState) -> GameState {
    match state.status {
        Status::Showing | Status::Repeating => GameState { status: Status::Paused, flash: None, ..state.clone() },
        Status::Paused => resume(state),
        Status::Ready | Status::Over => state.clone(),
    }
}

/// Pauses the playback, for when the window goes out of sight.
pub fn pause(state: &GameState) -> GameState {
    if state.status == Status::Showing {
        GameState { status: Status::Paused, flash: None, ..state.clone() }
    } else {
        state.clone()
    }
}

/// Goes on after a pause. The playback starts again from its first pad, so
/// no pad is missed, and the presses so far are forgotten.
fn resume(state: &GameState) -> GameState {
    GameState { status: Status::Showing, presses: Vec::new(), clock: -START_PAUSE, ..state.clone() }
}
