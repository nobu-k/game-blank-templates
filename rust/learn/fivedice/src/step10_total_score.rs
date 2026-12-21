//! Step 10: add up the score
//!
//! Return every score on the sheet added up, with the bonus from your
//! upper_bonus. Rows that aren't scored yet aren't in sheet: leave them out.
//!
//! ```text
//! sheet    Ones: 3, FullHouse: 25, Chance: 22    total 50
//! ```
//!
//! Right now the score is always 0: at the top, at the bottom of the sheet
//! and at the end of the game, so you can never set a best score.
//!
//! CATEGORIES holds all 13 categories, from Category::Ones to Category::Chance.

use fivedice::model::{CATEGORIES, Sheet};

use crate::step09_upper_bonus::upper_bonus;

pub fn total_score(sheet: &Sheet) -> u32 {
    // TODO: add up the sheet and the bonus.
    0
}
