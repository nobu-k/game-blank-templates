//! Step 3: spot a wrong letter
//!
//! After each guess, the line under the board says whether the letter is in
//! the word, and wrong letters are listed beside the balloons. This function
//! tells the game which letters are wrong.
//!
//! Return true if `letter` is not in `word`, and false if it is:
//!
//! ```text
//! is_miss("CAT", 'B')   --->   true     there's no B in CAT
//! is_miss("CAT", 'A')   --->   false
//! ```
//!
//! Right now this always returns false, so the game says yes to every letter.
//!
//! `word.contains('A')` is true if there is an A in `word`. And `!` turns
//! true into false, and false into true.

pub fn is_miss(word: &str, letter: char) -> bool {
    // TODO: replace this line.
    false
}
