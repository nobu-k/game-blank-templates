//! Step 8: notice when the code is cracked
//!
//! `answer` is what the game said about a guess, such as
//! `Answer { right_place: 2, wrong_place: 1 }`. Return true when it means that
//! the guess is the code: all CODE_LENGTH pegs, which is 4, have the right
//! color in the right place.
//!
//! Right now this always returns false, so even four dots don't end the game.

use codebreaker::model::{Answer, CODE_LENGTH};

pub fn is_solved(answer: Answer) -> bool {
    // TODO: replace this line.
    false
}
