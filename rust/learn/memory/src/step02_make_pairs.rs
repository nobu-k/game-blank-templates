//! Step 2: make pairs
//!
//! Before a game, the game asks this function for the pictures to put on the
//! cards, one number for each card. Right now every card gets picture 0, so
//! all of them show the same red circle.
//!
//! Return a Vec in which each picture from 0 up to, but not including,
//! pair_count appears twice, side by side:
//!
//! ```text
//! make_pairs(3)   --->   [0, 0, 1, 1, 2, 2]
//! ```
//!
//! The loop below already makes a Vec with the right number of cards. Change
//! what goes in it.

pub fn make_pairs(pair_count: usize) -> Vec<usize> {
    // TODO: put each picture in the Vec twice, instead of 0 for every card.
    let mut pictures = Vec::new();
    for card in 0..pair_count * 2 {
        pictures.push(0);
    }
    pictures
}
