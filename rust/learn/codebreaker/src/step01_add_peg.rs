//! Step 1: put a peg in the guess
//!
//! When you click a color, or press a key from 1 to 6, the game calls this
//! function. `guess` is the Vec of colors you picked so far, and `color` is
//! the one you picked now. Colors are numbers:
//!
//! ```text
//! 0 red    1 yellow    2 blue    3 green    4 purple    5 white
//! ```
//!
//! Return the guess with `color` added at the end:
//!
//! ```text
//! add_peg(vec![0, 2], 3)         --->   [0, 2, 3]
//! add_peg(vec![0, 2, 3, 1], 4)   --->   [0, 2, 3, 1]    it's full
//! ```
//!
//! A guess has room for CODE_LENGTH pegs, which is 4. When it's full, give it
//! back as it is.
//!
//! Right now this always gives `guess` back as it is, so nothing happens when
//! you pick a color.
//!
//! This function gets the guess itself, not a reference (&) to it. It owns
//! the guess, so it may change it and give it back. To change it, make it
//! mutable first: `let mut guess = guess;`. Then `guess.push(color);` adds
//! `color` at the end.

use codebreaker::model::{CODE_LENGTH, Code};

pub fn add_peg(guess: Code, color: usize) -> Code {
    // TODO: replace this line.
    guess
}
