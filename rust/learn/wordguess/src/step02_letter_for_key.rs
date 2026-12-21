//! Step 2: guess by typing
//!
//! When you press a key, the game calls this function with the key. A
//! letter key comes as the letter it types: "a" for the A key, or "A" while
//! Shift is held down. Other keys come by their name, as egui gives it:
//! "7" for the 7 key, "Enter", "Space", "Tab" and so on.
//!
//! Return the capital letter for a letter key, as `Some('A')`, and `None`
//! for any other key:
//!
//! ```text
//! letter_for_key("a")       --->   Some('A')
//! letter_for_key("Q")       --->   Some('Q')
//! letter_for_key("Enter")   --->   None
//! letter_for_key("7")       --->   None
//! ```
//!
//! Right now this returns `None` for every key, so typing does nothing.
//!
//! A letter key is one character long: `key.len() == 1`.
//! `key.chars().next()` gives `Some` with its first char, or `None` if
//! there is none; `let Some(first) = key.chars().next() else { return None };`
//! takes it out. `first.to_ascii_uppercase()` makes a char a capital.
//! ALPHABET is the string "ABCDEFGHIJKLMNOPQRSTUVWXYZ", and
//! `ALPHABET.contains(letter)` tells you whether `letter` is in it.

use wordguess::model::ALPHABET;

pub fn letter_for_key(key: &str) -> Option<char> {
    // TODO: replace this line.
    None
}
