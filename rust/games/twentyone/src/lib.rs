//! Twenty-One: draw cards to get closer to 21 than the dealer without going
//! over, and win chips.
//!
//! The rules are small functions, the ones learners write in learn/twentyone.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod cards;
pub mod game;
pub mod model;
pub mod pictures;
pub mod state;
pub mod steps;

use kit::{Entry, Meta};

pub use app::App;
use model::{Card, Outcome};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub new_deck: fn() -> Vec<Card>,
    pub card_label: fn(Card) -> String,
    pub shuffle: fn(&[Card], &mut dyn FnMut() -> f64) -> Vec<Card>,
    pub card_value: fn(Card) -> u32,
    pub hand_value: fn(&[Card]) -> u32,
    pub is_bust: fn(&[Card]) -> bool,
    pub is_natural: fn(&[Card]) -> bool,
    pub dealer_should_hit: fn(&[Card]) -> bool,
    pub outcome: fn(&[Card], &[Card]) -> Outcome,
    pub payout: fn(i32, Outcome) -> i32,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    new_deck: game::new_deck,
    card_label: game::card_label,
    shuffle: game::shuffle,
    card_value: game::card_value,
    hand_value: game::hand_value,
    is_bust: game::is_bust,
    is_natural: game::is_natural,
    dealer_should_hit: game::dealer_should_hit,
    outcome: game::outcome,
    payout: game::payout,
};

pub const META: Meta = Meta {
    id: "twentyone",
    title: "Twenty-One",
    blurb: "Draw cards to get closer to 21 than the dealer without going over, and win chips.",
    order: 95,
    icon: pictures::icon,
};

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/twentyone",
        package: "twentyone-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
