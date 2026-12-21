//! Five Dice: roll five dice up to three times a turn, then score them in one
//! of 13 rows of a score sheet.
//!
//! The rules are small functions, the ones learners write in learn/fivedice.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod describe;
pub mod dice;
pub mod game;
pub mod model;
pub mod state;
pub mod steps;

use kit::{Entry, Meta};

pub use app::App;
use model::{Category, Sheet};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    #[allow(clippy::type_complexity)]
    pub roll_dice: fn(&[u32], &[bool], &mut dyn FnMut() -> f64) -> Vec<u32>,
    pub count_faces: fn(&[u32]) -> [u32; 7],
    pub sum_of_dice: fn(&[u32]) -> u32,
    pub upper_score: fn(&[u32], u32) -> u32,
    pub has_of_a_kind: fn(&[u32], u32) -> bool,
    pub is_full_house: fn(&[u32]) -> bool,
    pub longest_run: fn(&[u32]) -> u32,
    pub score_for: fn(Category, &[u32]) -> u32,
    pub upper_bonus: fn(&Sheet) -> u32,
    pub total_score: fn(&Sheet) -> u32,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    roll_dice: game::roll_dice,
    count_faces: game::count_faces,
    sum_of_dice: game::sum_of_dice,
    upper_score: game::upper_score,
    has_of_a_kind: game::has_of_a_kind,
    is_full_house: game::is_full_house,
    longest_run: game::longest_run,
    score_for: game::score_for,
    upper_bonus: game::upper_bonus,
    total_score: game::total_score,
};

pub const META: Meta = Meta {
    id: "fivedice",
    title: "Five Dice",
    blurb: "Roll five dice up to three times a turn, then score them in one of 13 rows.",
    order: 68,
    icon: dice::icon,
};

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup { meta: META, folder: "learn/fivedice", package: "fivedice-learn", steps: steps::steps(), rules, make: |rules| Box::new(App::new(rules)) }
}
