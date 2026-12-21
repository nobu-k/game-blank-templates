//! Step 7: solve the puzzle
//!
//! The puzzle is solved when every row and every column is done. clues.rows
//! is a Vec of the clues of the rows, from the top, and clues.columns a Vec of
//! the clues of the columns, from the left. Each clue is a Vec of numbers,
//! such as vec![2, 1].
//!
//! Return true if every row of `grid` is done with its clue, and every column
//! too. If one line isn't done, return false. Your row_of, column_of and
//! line_done do most of the work.
//!
//! Don't compare the grid with the hidden picture! Some clues fit more than
//! one picture, and then any of them counts. Random puzzles can be like that.
//!
//! Right now this always returns false, so the game never ends.

use nonogram::model::{Clues, Grid};

use crate::step03_row_of::row_of;
use crate::step04_column_of::column_of;
use crate::step06_line_done::line_done;

pub fn is_solved(grid: &Grid, clues: &Clues) -> bool {
    // TODO: replace this line.
    false
}
