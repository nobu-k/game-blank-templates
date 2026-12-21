//! Words for lines of four, for the text under the board.

use crate::model::{Cell, ROWS};

const ROW_NAMES: [&str; 6] = ["the bottom row", "the second row", "the third row", "the fourth row", "the fifth row", "the top row"];

/// Such as "across the bottom row" for four cells in row 5.
pub fn line_name(cells: &[Cell]) -> String {
    let [first, second, ..] = cells else { return "in a row".into() };
    if first.row == second.row {
        let name = usize::try_from(ROWS as i32 - 1 - first.row).ok().and_then(|index| ROW_NAMES.get(index));
        return format!("across {}", name.copied().unwrap_or("a row"));
    }
    if first.col == second.col {
        return format!("stacked in column {}", first.col + 1);
    }
    let rises = (second.col - first.col) * (second.row - first.row) < 0;
    format!("diagonally, {} to the right", if rises { "up" } else { "down" })
}
