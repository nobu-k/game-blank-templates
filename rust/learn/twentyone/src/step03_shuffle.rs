//! Step 3: shuffle the deck
//!
//! The deck comes out of your new_deck in order, so every round deals the
//! same cards. Before each round, the game passes the deck to this function
//! to mix it up.
//!
//! Return a new Vec with the same cards as deck, in a random order. Here is a
//! way to do it in which every order is equally likely:
//!
//!   1. Make a copy of the deck: let mut result = deck.to_vec();
//!   2. Go through the positions from the last one down to 1. For each
//!      position i:
//!        - pick a random position j from 0 up to and including i:
//!          let j = (random() * (i + 1) as f64) as usize;
//!        - swap the cards at i and j.
//!   3. Return result.
//!
//! It's like drawing cards from a hat: the last place gets a random card, the
//! place before it a random one of those left, and so on.
//!
//! Call random() to get a random number: an f64 that is at least 0 and always
//! less than 1, such as 0.7316. Each call gives a new one.

use twentyone::model::Card;

pub fn shuffle(deck: &[Card], random: &mut dyn FnMut() -> f64) -> Vec<Card> {
    // TODO: shuffle the copy before you return it.
    let mut result = deck.to_vec();
    result
}
