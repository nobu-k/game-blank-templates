//! Grids as text, for the pictures, the tests and the learner's checks.

use crate::model::{Grid, Line, Mark};

/// What the symbols in a drawing mean.
pub const KEY: &str = "# filled  . empty\nx crossed out";

/// Reads a grid from a drawing that looks like the screen: one line of text
/// per row, top row first, with # for a filled square, x for a crossed out
/// one and . for an empty one. Spaces don't matter.
pub fn grid_from(drawing: &str) -> Grid {
    drawing
        .trim()
        .lines()
        .map(|text| {
            text.chars()
                .filter(|symbol| !symbol.is_whitespace())
                .map(|symbol| match symbol {
                    '#' => Mark::Filled,
                    'x' => Mark::Crossed,
                    _ => Mark::Empty,
                })
                .collect()
        })
        .collect()
}

/// One line of squares from a drawing such as "# # . x".
pub fn line_from(drawing: &str) -> Line {
    grid_from(drawing).swap_remove(0)
}

/// Draws a line the way line_from reads it.
pub fn draw_line(line: &[Mark]) -> String {
    line.iter()
        .map(|mark| match mark {
            Mark::Filled => "#",
            Mark::Crossed => "x",
            Mark::Empty => ".",
        })
        .collect::<Vec<_>>()
        .join(" ")
}

/// Draws a grid the way grid_from reads it.
pub fn draw(grid: &Grid) -> String {
    grid.iter().map(|line| draw_line(line)).collect::<Vec<_>>().join("\n")
}
