//! Your Word Guess functions, one file per step. Open them in order:
//! src/step01_masked_word.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero)]

pub mod step01_masked_word;
pub mod step02_letter_for_key;
pub mod step03_is_miss;
pub mod step04_misses_left;
pub mod step05_add_guess;
pub mod step06_letter_state;
pub mod step07_is_won;
pub mod step08_pick_word;
pub mod step09_streak_after;

/// The game runs on these: your functions.
pub const RULES: wordguess::Rules = wordguess::Rules {
    masked_word: step01_masked_word::masked_word,
    letter_for_key: step02_letter_for_key::letter_for_key,
    is_miss: step03_is_miss::is_miss,
    misses_left: step04_misses_left::misses_left,
    add_guess: step05_add_guess::add_guess,
    letter_state: step06_letter_state::letter_state,
    is_won: step07_is_won::is_won,
    pick_word: step08_pick_word::pick_word,
    streak_after: step09_streak_after::streak_after,
};
