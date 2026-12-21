//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, Cell};

/// What the numbers in a drawing mean.
pub const KEY: &str = "0 red, 1 yellow, 2 blue,\n3 green, 4 purple, 5 white";

/// Builds a board from a drawing that looks like the screen: the top row
/// first, and each number a color.
pub fn board_from(drawing: &str) -> Board {
    drawing.trim().lines().map(|line| line.split_whitespace().map(|color| color.parse().unwrap_or(0)).collect()).collect()
}

/// Draws a board the way board_from reads it.
pub fn draw(board: &Board) -> String {
    board.iter().map(|squares| squares.iter().map(u8::to_string).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join("\n")
}

/// A size × size grid with # on every cell in the list and . elsewhere.
pub fn draw_cells(size: usize, cells: &[Cell]) -> String {
    (0..size)
        .map(|row| (0..size).map(|col| if cells.contains(&Cell { col, row }) { "#" } else { "." }).collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}
