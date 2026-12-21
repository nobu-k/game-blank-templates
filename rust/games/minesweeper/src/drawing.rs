//! Boards as text, for tests and for the learner's checks. Each square is one character.

use crate::model::{Board, Cell, Square};

pub const KEY: &str = ".    covered square
*    covered mine
F    flag on a mine
f    flag, but no mine under it
0-8  revealed square, with its number
X    revealed mine";

fn square_from(char: &str) -> Square {
    let (is_mine, is_revealed, is_flagged) = match char {
        "." => (false, false, false),
        "*" => (true, false, false),
        "F" => (true, false, true),
        "f" => (false, false, true),
        "X" => (true, true, false),
        _ => (false, true, false),
    };
    Square { is_mine, is_revealed, is_flagged }
}

/// Builds a board from a drawing that looks like the screen, in the
/// characters of KEY. The number on a revealed square doesn't matter: any
/// digit will do.
pub fn board_from(drawing: &str) -> Board {
    drawing.trim().lines().map(|line| line.split_whitespace().map(square_from).collect()).collect()
}

fn mines_around(board: &Board, cell: Cell) -> usize {
    let mut count = 0;
    for row in cell.row.saturating_sub(1)..=cell.row + 1 {
        for col in cell.col.saturating_sub(1)..=cell.col + 1 {
            let is_mine = board.get(row).and_then(|squares| squares.get(col)).is_some_and(|square| square.is_mine);
            if (col, row) != (cell.col, cell.row) && is_mine {
                count += 1;
            }
        }
    }
    count
}

fn draw_square(board: &Board, square: Square, cell: Cell) -> String {
    let char = match (square.is_revealed, square.is_flagged, square.is_mine) {
        (true, _, true) => "X",
        (true, _, false) => return mines_around(board, cell).to_string(),
        (false, true, true) => "F",
        (false, true, false) => "f",
        (false, false, true) => "*",
        (false, false, false) => ".",
    };
    char.to_owned()
}

/// Draws a board the way board_from reads it.
pub fn draw(board: &Board) -> String {
    board
        .iter()
        .enumerate()
        .map(|(row, squares)| {
            squares.iter().enumerate().map(|(col, square)| draw_square(board, *square, Cell { col, row })).collect::<Vec<_>>().join(" ")
        })
        .collect::<Vec<_>>()
        .join("\n")
}

/// Draws only where the cells are, as *, on a board of size × size.
pub fn draw_cells(size: usize, cells: &[Cell]) -> String {
    (0..size)
        .map(|row| (0..size).map(|col| if cells.contains(&Cell { col, row }) { "*" } else { "." }).collect::<Vec<_>>().join(" "))
        .collect::<Vec<_>>()
        .join("\n")
}
