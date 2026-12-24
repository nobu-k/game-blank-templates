//! What every game shares: colors, drawing helpers, the list of games,
//! the checks for each step, and learning mode.

pub mod checks;
pub mod feedback;
pub mod guide;
pub mod learn;
pub mod lessons;
pub mod quiz;
pub mod random;
pub mod shell;
pub mod storage;
pub mod theme;
pub mod ui;

pub use eframe::egui;
/// What the window functions return: Ok, or why the window couldn't open.
pub type Result = eframe::Result;
pub use random::Random;
pub use eframe;
pub use shell::{Entry, Game, Meta, PlayApp, Window, play};
