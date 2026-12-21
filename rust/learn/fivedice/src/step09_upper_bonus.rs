//! Step 9: earn the bonus
//!
//! sheet holds the scores so far, by category. A row you haven't scored yet
//! isn't in it: sheet.get(&Category::Twos) gives None then, and Some(6) once
//! Twos scored 6. sheet.get(&category).copied().unwrap_or(0) gives the score,
//! or 0 for a row that isn't scored yet.
//!
//! When Ones to Sixes add up to 63 or more, you earn a bonus of 35 points.
//! That's three of each face, or a few more of the high ones. Return 35 when
//! the sheet earns it, and 0 when it doesn't.
//!
//! Right now everybody gets the bonus, even with an empty sheet.
//!
//! UPPER holds those six categories, from Category::Ones to Category::Sixes.

use fivedice::model::{Category, Sheet, UPPER};

pub fn upper_bonus(sheet: &Sheet) -> u32 {
    // TODO: only when Ones to Sixes add up to 63 or more.
    35
}
