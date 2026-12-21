//! Step 7: win the game
//!
//! Right now the game doesn't notice when you have found the word: it goes
//! on until the balloons are gone. This function tells it when you've won.
//!
//! Return true if every letter of `word` is in `guessed`, and false if one
//! or more are missing. Wrong letters in `guessed` don't matter.
//!
//! ```text
//! is_won("CAT", &['T', 'X', 'A', 'C'])   --->   true
//! is_won("CAT", &['C', 'A'])             --->   false    T is missing
//! is_won("BANANA", &['N', 'A', 'B'])     --->   true
//! ```
//!
//! Your `masked_word` from step 1 can help: what does it give once every
//! letter is found? Or go through the letters of `word`, and return false
//! as soon as one isn't in `guessed`.

use wordguess::model::BLANK;

use crate::step01_masked_word::masked_word;

pub fn is_won(word: &str, guessed: &[char]) -> bool {
    // TODO: replace this line.
    false
}
