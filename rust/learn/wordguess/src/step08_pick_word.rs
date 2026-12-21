//! Step 8: pick a random word
//!
//! Right now every game has the same word, BANANA, because this function
//! always picks the first word on the list. There are hundreds to choose
//! from!
//!
//! `words` holds entries such as `Entry { word: "CAT", category: "Animals" }`.
//! The category is the clue. Return one of the entries at random. For
//! example, with these four:
//!
//! ```text
//! 0  CAT    Animals
//! 1  APPLE  Food
//! 2  PARK   Places
//! 3  KITE   Toys
//!
//! pick_word(&words, 0.0)    --->   CAT, the first one
//! pick_word(&words, 0.5)    --->   PARK
//! pick_word(&words, 0.99)   --->   KITE, the last one
//! ```
//!
//! `random` is a random number that is at least 0 and always less than 1,
//! such as 0.7316. Multiply it by the number of entries, and drop everything
//! after the decimal point to get a position on the list.

use wordguess::model::Entry;

pub fn pick_word(words: &[Entry], random: f64) -> Entry {
    // TODO: replace this line.
    words[0]
}
