//! Step 6: color the keys
//!
//! The keys under the board can show which letters you tried: green for a
//! letter in the word, crossed out for a wrong one. A key you used can't be
//! pressed again. This function tells each key how to look.
//!
//! Return one of three LetterStates:
//!
//! - `LetterState::Unused` if `letter` isn't in `guessed`
//! - `LetterState::Wrong` if it is in `guessed`, but not in `word`
//! - `LetterState::Right` if it is in `guessed`, and in `word` too
//!
//! ```text
//! letter_state("CAT", &['A', 'B'], 'A')   --->   Right
//! letter_state("CAT", &['A', 'B'], 'B')   --->   Wrong
//! letter_state("CAT", &['A', 'B'], 'T')   --->   Unused    not tried yet
//! ```
//!
//! Right now every key is Unused, so they all look the same.
//!
//! Your `is_miss` from step 3 helps here too. A function can have more
//! than one `return`: it stops at the first one it gets to.

use wordguess::model::LetterState;

use crate::step03_is_miss::is_miss;

pub fn letter_state(word: &str, guessed: &[char], letter: char) -> LetterState {
    // TODO: replace this line.
    LetterState::Unused
}
