//! Grids as text, for the puzzles, the tests and the learner's checks.

use crate::model::Grid;

/// Reads a grid from text: 81 digits and dots (for empty cells) row by row,
/// from the top left. Spaces, line breaks and the lines of a drawing such as
/// draw makes are skipped.
pub fn grid_from(text: &str) -> Grid {
    let mut grid = [0; 81];
    let digits = text.chars().filter(|char| *char == '.' || char.is_ascii_digit());
    for (cell, char) in digits.take(81).enumerate() {
        grid[cell] = char.to_digit(10).unwrap_or(0) as u8;
    }
    grid
}

/// Draws a grid with lines between the boxes, and a dot for an empty cell.
pub fn draw(grid: &Grid) -> String {
    draw_with(|cell| if grid[cell] == 0 { ".".to_owned() } else { grid[cell].to_string() })
}

/// Draws the lines of a grid, with what show gives for each cell in it.
pub fn draw_with(show: impl Fn(usize) -> String) -> String {
    let mut rows = Vec::new();
    for row in 0..9 {
        if row == 3 || row == 6 {
            rows.push("------+-------+------".to_owned());
        }
        let cells: Vec<String> = (0..9).map(|col| show(row * 9 + col)).collect();
        rows.push([&cells[0..3], &cells[3..6], &cells[6..9]].map(|part| part.join(" ")).join(" | "));
    }
    rows.join("\n")
}
