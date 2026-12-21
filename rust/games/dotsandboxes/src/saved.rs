//! Keeps the chosen options between runs.

use kit::storage;

use crate::model::{LEVELS, Level, SIZES};

/// The number of players, the computer's level and the board size: at first
/// 1 player on Medium, 4 × 4.
pub fn load_options() -> (u8, Level, i32) {
    let players = if storage::get("dotsandboxes.players") == Some(2) { 2 } else { 1 };
    let level = storage::get("dotsandboxes.level")
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| LEVELS.get(index).copied())
        .unwrap_or(Level::Medium);
    let size = storage::get("dotsandboxes.size")
        .and_then(|size| i32::try_from(size).ok())
        .filter(|size| SIZES.contains(size))
        .unwrap_or(4);
    (players, level, size)
}

pub fn save_options(players: u8, level: Level, size: i32) {
    storage::set("dotsandboxes.players", i64::from(players));
    storage::set("dotsandboxes.level", LEVELS.iter().position(|&each| each == level).unwrap_or(1) as i64);
    storage::set("dotsandboxes.size", i64::from(size));
}
