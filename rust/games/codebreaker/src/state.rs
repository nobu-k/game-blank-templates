//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{CODE_LENGTH, COLORS, Code, GameState, MAX_GUESSES, Status, Turn};

/// A hidden code for a new game.
/// Each call of random gives a number from 0 up to, but not including, 1.
pub fn new_code(rules: &Rules, random: &mut dyn FnMut() -> f64) -> Code {
    (rules.random_code)(CODE_LENGTH, COLORS, random)
}

pub fn start_game(code: Code, best: Option<u32>, round: u32) -> GameState {
    GameState { code, history: Vec::new(), guess: Vec::new(), status: Status::Playing, best, is_record: false, round }
}

/// The state after picking a color for the next guess.
pub fn add(rules: &Rules, state: &GameState, color: usize) -> GameState {
    if state.status != Status::Playing {
        return state.clone();
    }
    GameState { guess: (rules.add_peg)(state.guess.clone(), color), ..state.clone() }
}

/// The state after taking back the last peg of the next guess.
pub fn remove(rules: &Rules, state: &GameState) -> GameState {
    if state.status != Status::Playing {
        return state.clone();
    }
    GameState { guess: (rules.remove_peg)(state.guess.clone()), ..state.clone() }
}

/// The state after checking the guess, if it is complete: a win, the last
/// guess gone, or the next row.
pub fn check(rules: &Rules, state: &GameState) -> GameState {
    if state.status != Status::Playing || !(rules.is_complete)(&state.guess) {
        return state.clone();
    }
    let turn = Turn { guess: state.guess.clone(), answer: (rules.answer)(&state.code, &state.guess) };
    let solved = (rules.is_solved)(turn.answer);
    let mut history = state.history.clone();
    history.push(turn);
    if solved {
        let guesses = history.len() as u32;
        let is_record = state.best.is_none_or(|best| guesses < best);
        let best = if is_record { Some(guesses) } else { state.best };
        return GameState { history, guess: Vec::new(), status: Status::Won, best, is_record, ..state.clone() };
    }
    let status = if history.len() >= MAX_GUESSES { Status::Lost } else { Status::Playing };
    GameState { history, guess: Vec::new(), status, ..state.clone() }
}

pub fn give_up(state: &GameState) -> GameState {
    if state.status != Status::Playing {
        return state.clone();
    }
    GameState { status: Status::GaveUp, ..state.clone() }
}

pub fn new_game(state: &GameState, code: Code) -> GameState {
    start_game(code, state.best, state.round + 1)
}
