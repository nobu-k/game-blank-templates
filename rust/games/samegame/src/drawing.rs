//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, Tile};

/// Builds a board from a drawing that looks like the screen: the top row
/// first, each number a color and . an empty cell.
pub fn board_from(drawing: &str) -> Board {
    let rows: Vec<Vec<&str>> = drawing.trim().lines().rev().map(|line| line.split_whitespace().collect()).collect();
    let mut next_id = 0;
    let mut board = Vec::new();
    for col in 0..rows[0].len() {
        let mut column = Vec::new();
        for row in &rows {
            if let Ok(color) = row[col].parse() {
                column.push(Tile { id: next_id, color });
                next_id += 1;
            }
        }
        board.push(column);
    }
    board
}

/// Draws a board the way board_from reads it, or only the tiles in only.
pub fn draw(board: &Board, only: Option<&[Tile]>) -> String {
    let height = board.iter().map(Vec::len).max().unwrap_or(0);
    let mut lines = Vec::new();
    for row in (0..height).rev() {
        let cells: Vec<String> = board
            .iter()
            .map(|column| match column.get(row) {
                Some(tile) if only.is_none_or(|only| only.contains(tile)) => tile.color.to_string(),
                _ => ".".to_owned(),
            })
            .collect();
        lines.push(cells.join(" "));
    }
    lines.join("\n")
}
