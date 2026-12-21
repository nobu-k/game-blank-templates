//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, Cell, EMPTY_BOARD, Move, Piece, Player};

/// Builds a board from a drawing that looks like the screen: the top row
/// first, y for a yellow piece, b for a blue one, Y and B for kings, and . for
/// an empty square.
pub fn board_from(drawing: &str) -> Board {
    let mut board = EMPTY_BOARD;
    for (row, line) in drawing.trim().lines().take(board.len()).enumerate() {
        for (col, square) in line.split_whitespace().take(board[row].len()).enumerate() {
            board[row][col] = match square {
                "y" => Some(Piece { player: Player::Yellow, is_king: false }),
                "Y" => Some(Piece { player: Player::Yellow, is_king: true }),
                "b" => Some(Piece { player: Player::Blue, is_king: false }),
                "B" => Some(Piece { player: Player::Blue, is_king: true }),
                _ => None,
            };
        }
    }
    board
}

fn char_for(square: Option<Piece>) -> &'static str {
    match square {
        Some(Piece { player: Player::Yellow, is_king: false }) => "y",
        Some(Piece { player: Player::Yellow, is_king: true }) => "Y",
        Some(Piece { player: Player::Blue, is_king: false }) => "b",
        Some(Piece { player: Player::Blue, is_king: true }) => "B",
        None => ".",
    }
}

/// Draws a board the way board_from reads it, one row per line, with some
/// cells marked by a character instead of their piece. The first mark wins.
pub fn draw(board: &Board, marks: &[(char, &[Cell])]) -> String {
    let rows: Vec<String> = board
        .iter()
        .enumerate()
        .map(|(row, squares)| {
            let chars: Vec<String> = squares
                .iter()
                .enumerate()
                .map(|(col, &square)| {
                    let cell = Cell { col: col as i32, row: row as i32 };
                    match marks.iter().find(|(_, cells)| cells.contains(&cell)) {
                        Some((mark, _)) => mark.to_string(),
                        None => char_for(square).into(),
                    }
                })
                .collect();
            chars.join(" ")
        })
        .collect();
    rows.join("\n")
}

/// Draws a board with moves on it: + where they start, * where they end and
/// x on the pieces they capture.
pub fn draw_moves(board: &Board, moves: &[Move]) -> String {
    let froms: Vec<Cell> = moves.iter().map(|mv| mv.from).collect();
    let tos: Vec<Cell> = moves.iter().map(|mv| mv.to).collect();
    let captured: Vec<Cell> = moves.iter().filter_map(|mv| mv.captured).collect();
    draw(board, &[('+', &froms), ('*', &tos), ('x', &captured)])
}
