//! Step 8: look one disc ahead
//!
//! Return Some(col) with a column where `disc` would get four in a row
//! right away, or None if there is none:
//!
//! ```text
//! 0 1 2 3 4 5 6
//! . . . . . . .
//! . . . . . . .
//! . . . . . . .       winning_column(&board, Disc::Red) is Some(0)
//! . . R . . . .       winning_column(&board, Disc::Yellow) is Some(1)
//! . . Y Y Y . .
//! . R R R Y . .
//! ```
//!
//! Yellow can't win in column 5: a disc there falls to the bottom row.
//!
//! Try each column with room: drop `disc` there and ask winner about the
//! new board. You wrote all the functions you need already.
//!
//! The computer on Medium asks this twice: first where it can win, and then
//! where you can win, so that it can block you there. Right now it never
//! finds a column, so Medium plays at random.

use fourinarow::model::{Board, Disc};

use crate::step02_drop_disc::drop_disc;
use crate::step04_valid_columns::valid_columns;
use crate::step06_winner::winner;

pub fn winning_column(board: &Board, disc: Disc) -> Option<usize> {
    // TODO: replace this line.
    None
}
