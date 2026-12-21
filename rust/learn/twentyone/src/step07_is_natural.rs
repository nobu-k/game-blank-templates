//! Step 7: spot a natural
//!
//! Twenty-one with the first two cards, an ace and a 10, J, Q or K, is a
//! natural: the best hand there is. Right now this always says no.
//!
//! Return true if cards are exactly two cards that make 21. Twenty-one
//! with three or more cards is good, but it is not a natural.
//!
//! ```text
//! A♠ K♥       true
//! 7♠ 7♥ 7♦    false: three cards
//! K♠ Q♥       false: 20
//! ```

use twentyone::model::Card;

use crate::step05_hand_value::hand_value;

pub fn is_natural(cards: &[Card]) -> bool {
    // TODO: replace this line.
    false
}
