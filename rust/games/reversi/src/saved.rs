//! Keeps the chosen options between runs.

use kit::storage;

use crate::model::{LEVELS, Level};

/// The number of players and the computer's level, 1 player on Medium at first.
pub fn load_options() -> (u8, Level) {
    let players = if storage::get("reversi.players") == Some(2) { 2 } else { 1 };
    let level = storage::get("reversi.level")
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| LEVELS.get(index).copied())
        .unwrap_or(Level::Medium);
    (players, level)
}

pub fn save_options(players: u8, level: Level) {
    storage::set("reversi.players", i64::from(players));
    storage::set("reversi.level", LEVELS.iter().position(|&each| each == level).unwrap_or(1) as i64);
}
