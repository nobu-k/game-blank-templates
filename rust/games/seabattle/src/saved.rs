//! Keeps the tally and the chosen level between runs.

use kit::storage;

use crate::model::{LEVELS, Level, Score, Tally};

fn level_key(level: Level) -> &'static str {
    match level {
        Level::Easy => "easy",
        Level::Hard => "hard",
    }
}

fn count(key: &str) -> u32 {
    storage::get(key).and_then(|value| u32::try_from(value).ok()).unwrap_or(0)
}

pub fn load_tally() -> Tally {
    LEVELS.map(|level| {
        let key = format!("seabattle.tally.{}", level_key(level));
        Score { wins: count(&format!("{key}.wins")), losses: count(&format!("{key}.losses")) }
    })
}

pub fn save_tally(tally: &Tally) {
    for (level, score) in LEVELS.into_iter().zip(tally) {
        let key = format!("seabattle.tally.{}", level_key(level));
        storage::set(&format!("{key}.wins"), i64::from(score.wins));
        storage::set(&format!("{key}.losses"), i64::from(score.losses));
    }
}

/// The level last played, Hard at first.
pub fn load_level() -> Level {
    storage::get("seabattle.level")
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| LEVELS.get(index).copied())
        .unwrap_or(Level::Hard)
}

pub fn save_level(level: Level) {
    storage::set("seabattle.level", level as i64);
}
