//! Step 4: pop a balloon for every wrong letter
//!
//! You start with 7 balloons. Each wrong letter pops one, and when they are
//! all gone, the game is over and shows the word. This function counts the
//! balloons that are left.
//!
//! `guessed` holds the letters guessed so far, and `chances` is the number
//! of balloons at the start. Return `chances`, minus one for every letter
//! in `guessed` that is not in `word`:
//!
//! ```text
//! misses_left("CAT", &[], 7)                     --->   7
//! misses_left("CAT", &['A', 'B'], 7)             --->   6    B is wrong
//! misses_left("CAT", &['X', 'C', 'Y', 'Z'], 7)   --->   4
//! ```
//!
//! Right now this returns `chances`, so no balloon ever pops.
//!
//! Your `is_miss` from step 3 tells you whether a letter is wrong. Go
//! through `guessed` with a loop, and count. `for &letter in guessed` gives
//! you each letter as a char.

use crate::step03_is_miss::is_miss;

pub fn misses_left(word: &str, guessed: &[char], chances: i32) -> i32 {
    // TODO: replace this line.
    chances
}
