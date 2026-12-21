//! Step 1: show the letters you found
//!
//! The board hides the word: you see a tile for each of its letters. This
//! function decides what the tiles show. `word` is the hidden word, in
//! capital letters, and `guessed` holds the letters guessed so far.
//!
//! Return the word with every letter that isn't in `guessed` changed to
//! BLANK, which is '_'. A blank shows as an empty tile.
//!
//! ```text
//! masked_word("BANANA", &[])           --->   "______"
//! masked_word("BANANA", &['A'])        --->   "_A_A_A"
//! masked_word("BANANA", &['N', 'A'])   --->   "_ANANA"
//! ```
//!
//! Right now this returns only blanks, so the letters you guess never show.
//!
//! One way to do it:
//!
//! 1. Start with an empty String: `let mut shown = String::new();`
//! 2. Go through the letters of the word one by one:
//!    `for letter in word.chars()`. Each `letter` is a char, such as 'A'.
//! 3. For each letter, push it onto `shown` if it is in `guessed`, and push
//!    BLANK if it isn't. `guessed.contains(&letter)` tells you which, and
//!    `shown.push('A')` puts an A at the end of `shown`.
//! 4. After the loop, give back `shown`.

use wordguess::model::BLANK;

pub fn masked_word(word: &str, guessed: &[char]) -> String {
    // TODO: replace this line.
    BLANK.to_string().repeat(word.len())
}
