//! Step 5: shuffle the cards
//!
//! The two cards of a pair lie side by side, so the game is far too easy.
//! Before a game, this function gets the pictures from your make_pairs and
//! mixes them up.
//!
//! Return a new Vec with the same numbers as list, in a random order. Here is
//! a way to do it in which every order is equally likely:
//!
//!   1. Make a copy of the list: let mut result = list.to_vec();
//!   2. Go through the positions from the last one down to 1. For each
//!      position i:
//!        - pick a random position j from 0 up to and including i:
//!          let j = (random() * (i + 1) as f64) as usize;
//!        - swap the numbers at i and j.
//!   3. Return result.
//!
//! It's like drawing numbers from a hat: the last place gets a random one, the
//! place before it a random one of those left, and so on.
//!
//! Call random() to get a random number: an f64 that is at least 0 and always
//! less than 1, such as 0.7316. Each call gives a new one.

pub fn shuffle(list: &[usize], random: &mut dyn FnMut() -> f64) -> Vec<usize> {
    // TODO: shuffle the copy before you return it.
    let mut result = list.to_vec();
    result
}
