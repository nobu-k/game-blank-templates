//! Your Twenty-One functions, one file per step. Open them in order:
//! src/step01_new_deck.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero, clippy::let_and_return)]

pub mod step01_new_deck;
pub mod step02_card_label;
pub mod step03_shuffle;
pub mod step04_card_value;
pub mod step05_hand_value;
pub mod step06_is_bust;
pub mod step07_is_natural;
pub mod step08_dealer_should_hit;
pub mod step09_outcome;
pub mod step10_payout;

/// The game runs on these: your functions.
pub const RULES: twentyone::Rules = twentyone::Rules {
    new_deck: step01_new_deck::new_deck,
    card_label: step02_card_label::card_label,
    shuffle: step03_shuffle::shuffle,
    card_value: step04_card_value::card_value,
    hand_value: step05_hand_value::hand_value,
    is_bust: step06_is_bust::is_bust,
    is_natural: step07_is_natural::is_natural,
    dealer_should_hit: step08_dealer_should_hit::dealer_should_hit,
    outcome: step09_outcome::outcome,
    payout: step10_payout::payout,
};
