//! Step 9: find out who won
//!
//! At the end of each round, the game asks this function how it went for you.
//! Right now every round is a push, a tie, so nobody ever wins.
//!
//! Return one of the four Outcomes:
//!
//! ```text
//! Outcome::Natural   you win with a natural
//! Outcome::Win       you win
//! Outcome::Push      a tie
//! Outcome::Lose      the dealer wins
//! ```
//!
//! Check these in this order, and return as soon as one is true:
//!
//!   1. If you are bust, you lose, even if the dealer is bust too: you went
//!      bust first, and the dealer didn't even play.
//!   2. If you have a natural and the dealer doesn't, it's a Natural.
//!   3. If the dealer is bust, you win.
//!   4. Otherwise compare the totals: the higher one wins, and the same total
//!      is a Push.
//!
//! player is your hand and dealer is the dealer's. Your functions from the
//! steps before do most of the work.

use twentyone::model::{Card, Outcome};

use crate::step05_hand_value::hand_value;
use crate::step06_is_bust::is_bust;
use crate::step07_is_natural::is_natural;

pub fn outcome(player: &[Card], dealer: &[Card]) -> Outcome {
    // TODO: replace this line.
    Outcome::Push
}
