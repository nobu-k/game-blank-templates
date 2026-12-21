//! Boards as text, for tests and for the learner's checks.

use crate::model::{Board, Cell, SIZE};

/// A way to win, for tests: 31 jumps, from and to as (column, row), that
/// leave one peg, in the center.
pub const SOLVED: [((i32, i32), (i32, i32)); 31] = [
    ((3, 1), (3, 3)), ((1, 2), (3, 2)), ((2, 4), (2, 2)), ((0, 4), (2, 4)), ((3, 4), (1, 4)), ((2, 1), (2, 3)),
    ((5, 4), (3, 4)), ((4, 6), (4, 4)), ((3, 4), (5, 4)), ((6, 4), (4, 4)), ((4, 3), (4, 5)), ((0, 2), (0, 4)),
    ((0, 4), (2, 4)), ((2, 4), (2, 2)), ((4, 1), (4, 3)), ((4, 3), (2, 3)), ((6, 2), (4, 2)), ((2, 3), (2, 1)),
    ((2, 6), (4, 6)), ((4, 6), (4, 4)), ((2, 5), (4, 5)), ((4, 5), (4, 3)), ((4, 3), (4, 1)), ((4, 0), (4, 2)),
    ((6, 3), (4, 3)), ((4, 3), (4, 1)), ((2, 0), (4, 0)), ((4, 0), (4, 2)), ((4, 2), (2, 2)), ((2, 1), (2, 3)),
    ((1, 3), (3, 3)),
];

/// The holes of the board, worked out here rather than with game.rs, which a
/// learner may not have finished.
pub fn is_hole(col: i32, row: i32) -> bool {
    (2..=4).contains(&col) || (2..=4).contains(&row)
}

/// Builds a board from a drawing that looks like the screen: the top row comes
/// first, o is a peg and . an empty hole, two characters per column. The
/// corners stay blank. The drawing may be indented.
pub fn board_from(drawing: &str) -> Board {
    let lines: Vec<&str> = drawing.lines().filter(|line| !line.trim().is_empty()).collect();
    let indent = lines.iter().map(|line| line.len() - line.trim_start().len()).min().unwrap_or(0);
    (0..SIZE)
        .map(|row| {
            (0..SIZE)
                .map(|col| {
                    let line = lines.get(row as usize).copied().unwrap_or("");
                    line.as_bytes().get(indent + col as usize * 2) == Some(&b'o') && is_hole(col, row)
                })
                .collect()
        })
        .collect()
}

/// Draws a board the way board_from reads it, with x on the marked cells.
pub fn draw(board: &Board, marked: &[Cell]) -> String {
    let lines: Vec<String> = board
        .iter()
        .enumerate()
        .map(|(row, pegs)| {
            let marks: Vec<&str> = pegs
                .iter()
                .enumerate()
                .map(|(col, peg)| {
                    let (col, row) = (col as i32, row as i32);
                    if marked.contains(&Cell { col, row }) {
                        "x"
                    } else if !is_hole(col, row) {
                        " "
                    } else if *peg {
                        "o"
                    } else {
                        "."
                    }
                })
                .collect();
            marks.join(" ").trim_end().to_owned()
        })
        .collect();
    lines.join("\n")
}

/// draw with the column numbers above and the row numbers beside it.
pub fn draw_with_numbers(board: &Board) -> String {
    let columns = board.first().map_or(SIZE as usize, Vec::len);
    let top = format!("   {}", (0..columns).map(|col| col.to_string()).collect::<Vec<_>>().join(" "));
    let rows = draw(board, &[]).lines().enumerate().map(|(row, line)| format!("{row}  {line}").trim_end().to_owned()).collect::<Vec<_>>();
    std::iter::once(top).chain(rows).collect::<Vec<_>>().join("\n")
}
