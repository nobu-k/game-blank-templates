//! Step 3: know when a guess is ready
//!
//! A guess can be checked once it has all its pegs: CODE_LENGTH, which is 4.
//! Return true when `guess` has that many, and false when it has fewer.
//!
//! Right now this always returns false, so the Check button stays pale and
//! Enter does nothing.
//!
//! `guess` is a slice, `&[usize]`: a view of the pegs in a Vec, to read
//! them without owning them. `guess.len()` works on it just like on a Vec.

use codebreaker::model::CODE_LENGTH;

pub fn is_complete(guess: &[usize]) -> bool {
    // TODO: replace this line.
    false
}
