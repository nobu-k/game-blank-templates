//! Step 5: spot four in a row
//!
//! Four in a row can run across, down or diagonally. To check one, start at
//! a cell and take three steps in a direction. A direction says how far one
//! step goes: Cell { col: 1, row: 0 } is one column to the right,
//! Cell { col: 0, row: 1 } one row down, and Cell { col: 1, row: -1 }
//! diagonally up to the right.
//!
//! ```text
//!    0 1 2 3 4 5 6
//! 0  . . . . . . .
//! 1  . . . . . . .     From start Cell { col: 0, row: 5 } in direction
//! 2  . . . R . . .     Cell { col: 1, row: -1 }, the cells are
//! 3  . . R Y . . .     Cell { col: 0, row: 5 }, Cell { col: 1, row: 4 },
//! 4  . R Y Y . . .     Cell { col: 2, row: 3 } and Cell { col: 3, row: 2 }.
//! 5  R Y Y R . . .     They all hold Some(Disc::Red), so return those four.
//! ```
//!
//! If the four cells all hold the same disc, return them in a Vec, from
//! `start` on. If they don't, return an empty Vec. Watch out for two things:
//!
//! ```text
//! - Four empty spaces are all the same too (None), but they aren't four
//!   in a row.
//! - The line can run off the board. board[6] stops the program with
//!   "index out of bounds", but board.get(6) gives None instead. And
//!   cell.col and cell.row are i32s, which can be negative, but an array
//!   index is a usize, which can't: deal with negative numbers first.
//! ```
//!
//! The game asks this about every cell and direction, and lights up the
//! cells it gets back. Right now the Vec is always empty, so nothing lights
//! up.

use fourinarow::model::{Board, Cell, Direction};

pub fn line_of_four(board: &Board, start: Cell, direction: Direction) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
