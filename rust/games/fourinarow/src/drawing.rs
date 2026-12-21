//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, Disc, EMPTY_BOARD, ROWS};

/// Builds a board from a drawing that looks like the screen, such as
/// ". Y . . . . . / R R . . . . .": the top row first, R for red, Y for
/// yellow and . for an empty space. Rows left out at the top are empty.
pub fn board_from(drawing: &str) -> Board {
    let rows: Vec<Vec<Option<Disc>>> = drawing
        .split(['\n', '/'])
        .map(|line| line.chars().filter(|c| !c.is_whitespace()).collect::<String>())
        .filter(|line| !line.is_empty())
        .map(|line| {
            line.chars()
                .map(|c| match c {
                    'R' => Some(Disc::Red),
                    'Y' => Some(Disc::Yellow),
                    _ => None,
                })
                .collect()
        })
        .collect();
    let mut board = EMPTY_BOARD;
    let top = ROWS.saturating_sub(rows.len());
    for (row, spaces) in board.iter_mut().skip(top).zip(rows) {
        for (space, disc) in row.iter_mut().zip(spaces) {
            *space = disc;
        }
    }
    board
}

/// Draws a board the way board_from reads it, one row per line.
pub fn draw(board: &Board) -> String {
    let rows: Vec<String> = board
        .iter()
        .map(|row| {
            let spaces: Vec<&str> = row
                .iter()
                .map(|space| match space {
                    Some(Disc::Red) => "R",
                    Some(Disc::Yellow) => "Y",
                    None => ".",
                })
                .collect();
            spaces.join(" ")
        })
        .collect();
    rows.join("\n")
}
