//! Dice and sheets as text, for the checks in learn/ and the tests. This file
//! must not use game.rs: in learning mode that is the learner's code.

use crate::model::{CATEGORIES, LOWER, Sheet};

/// The scores on a sheet, one per line in sheet order, such as Fours: 16.
pub fn describe_sheet(sheet: &Sheet) -> String {
    let lines: Vec<String> = CATEGORIES.iter().filter_map(|category| sheet.get(category).map(|score| format!("{category:?}: {score}"))).collect();
    if lines.is_empty() { "nothing scored yet: an empty sheet".to_string() } else { lines.join("\n") }
}

/// What the rows of the lower half score with some dice, one per line, as the sheet shows them.
pub fn describe_lower(scores: &[u32]) -> String {
    LOWER
        .iter()
        .enumerate()
        .map(|(index, category)| match scores.get(index) {
            Some(score) => format!("{category:?}: {score}"),
            None => format!("{category:?}: missing"),
        })
        .collect::<Vec<String>>()
        .join("\n")
}
