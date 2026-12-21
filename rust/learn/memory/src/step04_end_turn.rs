//! Step 4: end a turn
//!
//! When two cards are face up, the game waits a moment and then calls this
//! function. Right now it turns both of them face down again, even when they
//! are a pair.
//!
//! Return the cards with the two Up cards
//!
//!   - Found if they are a pair, so they stay face up from now on,
//!   - Down if they are not, so they turn back.
//!
//! All the other cards stay as they are.
//!
//!   1. Find the two cards that are Up. This makes a Vec of them:
//!
//!      ```text
//!      let face_up: Vec<Card> = cards.iter().filter(|card| card.status == Status::Up).copied().collect();
//!      ```
//!
//!   2. Ask your is_match whether they are a pair, and decide on their new
//!      status: Status::Found or Status::Down.
//!   3. Use that status instead of Status::Down in the loop below.
//!
//! This function owns the cards it gets, so it may change them and give them
//! back, as the loop below does.

use memory::model::{Card, Status};

use crate::step03_is_match::is_match;

pub fn end_turn(cards: Vec<Card>) -> Vec<Card> {
    // TODO: keep the two cards face up when they are a pair.
    let mut cards = cards;
    for card in &mut cards {
        if card.status == Status::Up {
            card.status = Status::Down;
        }
    }
    cards
}
