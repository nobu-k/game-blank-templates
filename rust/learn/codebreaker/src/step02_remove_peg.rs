//! Step 2: take a peg back
//!
//! When you press Backspace, or the button next to the colors, the game calls
//! this function. Return the guess without its last peg:
//!
//! ```text
//! remove_peg(vec![0, 2, 3])   --->   [0, 2]
//! remove_peg(vec![5])         --->   []
//! ```
//!
//! Right now this gives `guess` back as it is, so there's no taking pegs back.
//!
//! Like add_peg, this function owns the guess, so it may change it.
//! `guess.pop();` takes the last item off a Vec. What should it do with an
//! empty guess? And what does pop do then?

use codebreaker::model::Code;

pub fn remove_peg(guess: Code) -> Code {
    // TODO: replace this line.
    guess
}
