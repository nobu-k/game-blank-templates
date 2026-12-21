//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, Cell};

/// Builds a board from a drawing that looks like the screen: the top row
/// first, # a light that is on and . one that is off.
pub fn board_from(drawing: &str) -> Board {
    drawing.trim().lines().map(|line| line.split_whitespace().map(|light| light == "#").collect()).collect()
}

/// Draws a board the way board_from reads it, with x on the marked cells.
pub fn draw(board: &Board, marked: &[Cell]) -> String {
    board
        .iter()
        .enumerate()
        .map(|(row, lights)| {
            lights
                .iter()
                .enumerate()
                .map(|(col, &lit)| {
                    if marked.contains(&Cell { col: col as i32, row: row as i32 }) {
                        "x"
                    } else if lit {
                        "#"
                    } else {
                        "."
                    }
                })
                .collect::<Vec<_>>()
                .join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}
