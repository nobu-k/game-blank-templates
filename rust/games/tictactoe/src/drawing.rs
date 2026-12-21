//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, EMPTY_BOARD, Mark};

/// Builds a board from a drawing that looks like the screen, such as
/// "X O . / . X . / . . O": the top row first, . for an empty square.
/// Spaces, slashes and line breaks are left out.
pub fn board_from(drawing: &str) -> Board {
    let mut board = EMPTY_BOARD;
    let squares = drawing.chars().filter(|c| !c.is_whitespace() && *c != '/');
    for (square, c) in squares.take(9).enumerate() {
        board[square] = match c {
            'X' => Some(Mark::X),
            'O' => Some(Mark::O),
            _ => None,
        };
    }
    board
}

/// Draws a board the way board_from reads it, one row per line.
pub fn draw(board: &Board) -> String {
    let rows: Vec<String> = board
        .chunks(3)
        .map(|row| {
            let squares: Vec<&str> = row
                .iter()
                .map(|square| match square {
                    Some(Mark::X) => "X",
                    Some(Mark::O) => "O",
                    None => ".",
                })
                .collect();
            squares.join(" ")
        })
        .collect();
    rows.join("\n")
}
