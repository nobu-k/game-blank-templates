//! Step 1: turn over a card
//!
//! The cards are a Vec, in the order you read a page: left to right, then the
//! next row. Each card has a picture (a number) and a status:
//!
//! ```text
//! Status::Down     face down: you see its back
//! Status::Up       face up, while you look for its partner
//! Status::Found    face up for good: it's half of a pair you found
//! ```
//!
//! When you click a card, the game asks this function whether it may turn it
//! over. Right now the answer is always false, so clicks do nothing.
//!
//! Return true if the card at index is face down and fewer than two cards are
//! Up. Otherwise return false: a card that is already face up can't be turned
//! over, and a turn is only two cards.

use memory::model::{Card, Status};

pub fn can_flip(cards: &[Card], index: usize) -> bool {
    // TODO: replace this line.
    false
}
