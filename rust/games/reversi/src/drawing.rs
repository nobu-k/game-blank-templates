//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, Cell, EMPTY_BOARD, Player};

/// Builds a board from a drawing that looks like the screen: the top row
/// first, Y for a yellow disc, P for a purple one and . for an empty square.
pub fn board_from(drawing: &str) -> Board {
    let mut board = EMPTY_BOARD;
    for (row, line) in drawing.trim().lines().take(board.len()).enumerate() {
        for (col, square) in line.split_whitespace().take(board[row].len()).enumerate() {
            board[row][col] = match square {
                "Y" => Some(Player::Yellow),
                "P" => Some(Player::Purple),
                _ => None,
            };
        }
    }
    board
}

/// Draws a board the way board_from reads it, one row per line, with some
/// cells marked by a character instead of their disc. The first mark wins.
pub fn draw(board: &Board, marks: &[(char, &[Cell])]) -> String {
    let rows: Vec<String> = board
        .iter()
        .enumerate()
        .map(|(row, squares)| {
            let chars: Vec<String> = squares
                .iter()
                .enumerate()
                .map(|(col, square)| {
                    let cell = Cell { col: col as i32, row: row as i32 };
                    if let Some((mark, _)) = marks.iter().find(|(_, cells)| cells.contains(&cell)) {
                        return mark.to_string();
                    }
                    match square {
                        Some(Player::Yellow) => "Y".into(),
                        Some(Player::Purple) => "P".into(),
                        None => ".".into(),
                    }
                })
                .collect();
            chars.join(" ")
        })
        .collect();
    rows.join("\n")
}
