//! The shapes of Echo's data, and the numbers that define the game.

/// The keys of the keyboard, as egui names them: `Key::Num1`, `Key::ArrowUp`, …
pub use kit::egui::Key;

/// One of the four pads, by its number:
///
/// ```text
/// 0  1
/// 2  3
/// ```
pub type Pad = usize;

pub const PAD_COUNT: usize = 4;

/// The part of its turn in the playback that a pad is lit: the first three
/// quarters. The last quarter is dark, so the same pad twice blinks twice.
pub const LIT_PART: f64 = 0.75;

/// Seconds a pad stays lit after a press.
pub const FLASH_SECONDS: f64 = 0.22;

/// Seconds of quiet before the playback starts in a new game.
pub const START_PAUSE: f64 = 0.7;

/// Seconds between the last press of a round and the next playback.
pub const ROUND_PAUSE: f64 = 1.0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Waiting for Start. Pressing a pad only plays it.
    Ready,
    /// The game plays the sequence, and presses don't count.
    Showing,
    /// The player presses the pads.
    Repeating,
    /// Stopped. Going on plays the sequence again from its start.
    Paused,
    /// A wrong pad ended the game.
    Over,
}

/// A pad lit by a press, for `seconds` more.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    pub pad: Pad,
    pub seconds: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    /// The pads the game shows this round. Round 1 has one.
    pub sequence: Vec<Pad>,
    /// The pads pressed this round.
    pub presses: Vec<Pad>,
    pub status: Status,
    /// While showing: the seconds since the playback began. Below 0 during
    /// the pause before it.
    pub clock: f64,
    pub flash: Option<Flash>,
    /// The longest sequence repeated in this game.
    pub score: u32,
    pub best: u32,
    /// Whether this game ended with a new best score.
    pub is_record: bool,
    /// Counts every press, so two quick presses of one pad are two flashes.
    pub press_count: u32,
    /// Counts the games played.
    pub game: u32,
}
