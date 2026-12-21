//! Boards as text, for tests and for the learner's checks.

use crate::model::Board;

/// Builds a board from a drawing that looks like the screen: the top row
/// first, and . for an empty square.
pub fn board_from(drawing: &str) -> Board {
    drawing.trim().lines().map(|line| line.split_whitespace().map(|each| each.parse().unwrap_or(0)).collect()).collect()
}

/// Draws a board the way board_from reads it, with the numbers lined up.
pub fn draw(board: &Board) -> String {
    let texts: Vec<Vec<String>> =
        board.iter().map(|row| row.iter().map(|&value| if value == 0 { ".".to_owned() } else { value.to_string() }).collect()).collect();
    let width = texts.iter().flatten().map(String::len).max().unwrap_or(1).max(1);
    texts.iter().map(|row| row.iter().map(|text| format!("{text:>width$}")).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}
