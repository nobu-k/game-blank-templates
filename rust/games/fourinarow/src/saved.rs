//! Keeps the tally and the chosen options between runs.

use kit::storage;

use crate::model::{LEVELS, Level, OPPONENTS, Opponent, Score, Tally};

fn opponent_key(opponent: Opponent) -> &'static str {
    match opponent {
        Opponent::Easy => "easy",
        Opponent::Medium => "medium",
        Opponent::Hard => "hard",
        Opponent::Friend => "friend",
    }
}

fn count(key: &str) -> u32 {
    storage::get(key).and_then(|value| u32::try_from(value).ok()).unwrap_or(0)
}

pub fn load_tally() -> Tally {
    OPPONENTS.map(|opponent| {
        let key = format!("fourinarow.tally.{}", opponent_key(opponent));
        Score { red: count(&format!("{key}.red")), yellow: count(&format!("{key}.yellow")), draws: count(&format!("{key}.draws")) }
    })
}

pub fn save_tally(tally: &Tally) {
    for (opponent, score) in OPPONENTS.into_iter().zip(tally) {
        let key = format!("fourinarow.tally.{}", opponent_key(opponent));
        storage::set(&format!("{key}.red"), i64::from(score.red));
        storage::set(&format!("{key}.yellow"), i64::from(score.yellow));
        storage::set(&format!("{key}.draws"), i64::from(score.draws));
    }
}

/// The number of players and the computer's level, 1 player on Medium at first.
pub fn load_options() -> (u8, Level) {
    let players = if storage::get("fourinarow.players") == Some(2) { 2 } else { 1 };
    let level = storage::get("fourinarow.level")
        .and_then(|index| usize::try_from(index).ok())
        .and_then(|index| LEVELS.get(index).copied())
        .unwrap_or(Level::Medium);
    (players, level)
}

pub fn save_options(players: u8, level: Level) {
    storage::set("fourinarow.players", i64::from(players));
    storage::set("fourinarow.level", LEVELS.iter().position(|&each| each == level).unwrap_or(1) as i64);
}
