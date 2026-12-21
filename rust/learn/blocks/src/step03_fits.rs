//! Step 3: keep pieces in the well
//!
//! Before every move, the game asks this function whether the piece could be
//! on the cells it would move to. Return true if every one of `cells` is
//! inside the well and empty, and false if even one isn't.
//!
//! The well is a Vec of 20 rows, top row first, and each row is a Vec of 10
//! squares. `well[row][col]` is None for an empty square, or Some with the
//! shape whose block landed there, such as Some(Shape::T). The index has to
//! be a usize: `well[cell.row as usize][cell.col as usize]`.
//!
//! A cell is inside the well if its col is from 0 to COLS - 1 and its row from
//! 0 to ROWS - 1. Check that before you look in the well: `well[20]` doesn't
//! exist, and -1 as usize is a huge number, so reading a square there stops
//! the program with "index out of bounds".
//!
//! Right now this only checks the floor, so pieces slide out through the
//! walls.

use blocks::model::{COLS, Cell, ROWS, Well};

pub fn fits(well: &Well, cells: &[Cell]) -> bool {
    // TODO: check the walls, the top and the squares of the well too.
    cells.iter().all(|cell| cell.row < ROWS)
}
