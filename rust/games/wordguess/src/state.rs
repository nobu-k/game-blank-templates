//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{CHANCES, Entry, GameState, News, Status, Streak};
use crate::words::words;

/// A word for a new game. random is from 0 up to, but not including, 1.
pub fn new_entry(rules: &Rules, random: f64) -> Entry {
    (rules.pick_word)(words(), random)
}

pub fn start_game(entry: Entry, streak: Streak, round: u32, news: News) -> GameState {
    GameState { entry, guessed: Vec::new(), status: Status::Playing, streak, is_record: false, news, round }
}

/// The state after guessing a letter, by clicking its key or typing it.
pub fn guess(rules: &Rules, state: &GameState, letter: char) -> GameState {
    if state.status != Status::Playing {
        return state.clone();
    }
    let guessed = (rules.add_guess)(state.guessed.clone(), letter);
    if guessed.len() == state.guessed.len() {
        return GameState { news: News::Again(letter), ..state.clone() };
    }

    let word = state.entry.word;
    let news = if (rules.is_miss)(word, letter) { News::Wrong(letter) } else { News::Right(letter) };
    let won = (rules.is_won)(word, &guessed);
    let lost = !won && (rules.misses_left)(word, &guessed, CHANCES) <= 0;
    if !won && !lost {
        return GameState { guessed, news, ..state.clone() };
    }

    let streak = (rules.streak_after)(state.streak, won);
    GameState {
        guessed,
        news,
        status: if won { Status::Won } else { Status::Lost },
        streak,
        is_record: won && streak.best > state.streak.best,
        ..state.clone()
    }
}

/// The state after pressing a key: the letter it types, such as "a", or its
/// name, such as "Enter".
pub fn press_key(rules: &Rules, state: &GameState, key: &str) -> GameState {
    match (rules.letter_for_key)(key) {
        Some(letter) => guess(rules, state, letter),
        None => state.clone(),
    }
}

/// A new word. Leaving a word halfway counts as not finding it.
pub fn new_game(rules: &Rules, state: &GameState, random: f64) -> GameState {
    let left_halfway = state.status == Status::Playing && !state.guessed.is_empty();
    let streak = if left_halfway { (rules.streak_after)(state.streak, false) } else { state.streak };
    let news = if left_halfway && state.streak.current > 0 { News::Skipped } else { News::Start };
    start_game(new_entry(rules, random), streak, state.round + 1, news)
}
