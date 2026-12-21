//! Keeps the win streak between runs.

use kit::storage;

use crate::model::Streak;

const CURRENT_KEY: &str = "wordguess.streak";
const BEST_KEY: &str = "wordguess.best";

/// A streak from whatever was stored, or a streak of 0 if it makes no sense.
pub fn read_streak(current: Option<i64>, best: Option<i64>) -> Streak {
    let count = |value: Option<i64>| value.and_then(|value| u32::try_from(value).ok()).unwrap_or(0);
    let now = count(current);
    Streak { current: now, best: now.max(count(best)) }
}

pub fn load_streak() -> Streak {
    read_streak(storage::get(CURRENT_KEY), storage::get(BEST_KEY))
}

pub fn save_streak(streak: Streak) {
    storage::set(CURRENT_KEY, i64::from(streak.current));
    storage::set(BEST_KEY, i64::from(streak.best));
}
