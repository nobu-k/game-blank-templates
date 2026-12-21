//! Step 1: find where a disc lands
//!
//! The board is an array of six rows, from the top row down. Each row is an
//! array of seven spaces, from the left. A space holds Some(Disc::Red),
//! Some(Disc::Yellow), or None while it's empty. So board[row][col] is the
//! space in that row and column:
//!
//! ```text
//!           col
//!           0 1 2 3 4 5 6
//!    row 0  . . . . . . .
//!        1  . . . . . . .
//!        2  . . . . . . .       board[5][3] is Some(Disc::Red)
//!        3  . . . . . . .       board[4][3] is Some(Disc::Yellow)
//!        4  . . . Y . . .       board[3][3] is None
//!        5  . . R R . . .
//! ```
//!
//! A disc dropped into a column falls to the lowest empty space. Return
//! Some(row) with the row of that space: on this board Some(3) for column 3,
//! Some(4) for column 2 and Some(5) for column 0. If the column is full,
//! return None.
//!
//! The game shows a faint disc where yours would land. Right now this always
//! says row 0, so that disc floats at the top.

use fourinarow::model::{Board, ROWS};

pub fn lowest_empty_row(board: &Board, col: usize) -> Option<usize> {
    // TODO: replace this line.
    Some(0)
}
