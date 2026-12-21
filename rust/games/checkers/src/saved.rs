//! Keeps the chosen options between runs.

use kit::storage;

use crate::model::{LEVELS, Level};

/// The number of players and the computer's level, 1 player on Easy at first.
pub fn load_options() -> (u8, Level) {
    let players = if storage::get("checkers.players") == Some(2) { 2 } else { 1 };
    let level = storage::get("checkers.level")
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| LEVELS.get(index).copied())
        .unwrap_or(Level::Easy);
    (players, level)
}

pub fn save_options(players: u8, level: Level) {
    storage::set("checkers.players", i64::from(players));
    storage::set("checkers.level", LEVELS.iter().position(|&each| each == level).unwrap_or(0) as i64);
}
