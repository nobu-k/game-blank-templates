//! Echo: watch the pads light up, then play them back. Each round adds one more.
//!
//! The rules are small functions, the ones learners write in learn/echo.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.
//!
//! The web and Python versions give each pad its own note. This one has no
//! sound: the pads light up just the same, silently.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod pads;
pub mod pictures;
pub mod state;
pub mod steps;

use kit::{Entry, Meta};

pub use app::App;
use model::{Key, Pad};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub pad_for_key: fn(Key) -> Option<Pad>,
    pub is_round_complete: fn(&[Pad], &[Pad]) -> bool,
    pub extend_sequence: fn(Vec<Pad>, f64) -> Vec<Pad>,
    pub is_correct_so_far: fn(&[Pad], &[Pad]) -> bool,
    pub lit_pad_at: fn(&[Pad], f64, f64) -> Option<Pad>,
    pub speed_for: fn(usize) -> f64,
    pub best_after: fn(u32, u32) -> u32,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    pad_for_key: game::pad_for_key,
    is_round_complete: game::is_round_complete,
    extend_sequence: game::extend_sequence,
    is_correct_so_far: game::is_correct_so_far,
    lit_pad_at: game::lit_pad_at,
    speed_for: game::speed_for,
    best_after: game::best_after,
};

pub const META: Meta = Meta {
    id: "echo",
    title: "Echo",
    blurb: "Watch the pads light up, then play them back. Each round adds one more.",
    order: 15,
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
        folder: "learn/echo",
        package: "echo-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
