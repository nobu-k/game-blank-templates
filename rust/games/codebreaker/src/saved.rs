//! Keeps the best score and the chosen option between runs.

use kit::storage;

use crate::model::MAX_GUESSES;

const BEST_KEY: &str = "codebreaker.best";
const SHOW_POSSIBLE_KEY: &str = "codebreaker.show_possible";

/// A best score from whatever was stored: a whole number of guesses, or None.
pub fn read_best(stored: Option<i64>) -> Option<u32> {
    stored.filter(|guesses| (1..=MAX_GUESSES as i64).contains(guesses)).map(|guesses| guesses as u32)
}

pub fn load_best() -> Option<u32> {
    read_best(storage::get(BEST_KEY))
}

pub fn save_best(best: Option<u32>) {
    storage::set(BEST_KEY, best.map_or(0, i64::from));
}

/// Whether to show how many codes are still possible. Off unless chosen.
pub fn load_show_possible() -> bool {
    storage::get(SHOW_POSSIBLE_KEY) == Some(1)
}

pub fn save_show_possible(show: bool) {
    storage::set(SHOW_POSSIBLE_KEY, i64::from(show));
}
