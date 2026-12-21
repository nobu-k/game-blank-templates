//! Step 5: don't count a letter twice
//!
//! When you click or type a letter, the game calls this function to add it
//! to the guessed letters. Right now it adds the letter even when it is
//! there already. Try a wrong letter twice: two balloons pop. That isn't
//! fair!
//!
//! Return the guessed letters with `letter` added at the end, or as they
//! are if the letter is there already:
//!
//! ```text
//! add_guess(vec![], 'A')           --->   ['A']
//! add_guess(vec!['A', 'B'], 'C')   --->   ['A', 'B', 'C']
//! add_guess(vec!['A', 'B'], 'A')   --->   ['A', 'B']        tried already
//! ```
//!
//! This function gets the Vec itself, not a reference (&) to it. It owns
//! `guessed`, so it may change it and give it back: that's what the
//! starter does with `push`. `guessed.contains(&letter)` tells you
//! whether the letter is there already.

pub fn add_guess(guessed: Vec<char>, letter: char) -> Vec<char> {
    // TODO: add the letter only if it isn't there yet.
    let mut guessed = guessed;
    guessed.push(letter);
    guessed
}
