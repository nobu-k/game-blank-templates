//! Step 6: put the food somewhere new
//!
//! This picks where food appears: at the start, and each time the snake eats.
//! Right now that's always the same cell. Return a random cell instead, but
//! never one the snake is on.
//!
//! One way to do it:
//!
//! ```text
//! 1. Make an empty Vec: let mut free = Vec::new();
//! 2. Loop over the rows: for row in 0..ROWS. Inside that loop, loop over
//!    the columns: for col in 0..COLS. That visits every cell, row by row,
//!    the way you read a page.
//! 3. For each Cell { col, row }, find out with same_cell whether a part of
//!    the snake is on it. If none is, push the cell onto free.
//! 4. Pick a cell from the Vec:
//!    free.get((random * free.len() as f64) as usize).copied()
//! ```
//!
//! `random` is a random number that is at least 0 and always less than 1, so
//! the index is always inside the Vec. Go row by row: the checks pass in a
//! fixed number, so they expect one particular cell.
//!
//! If the snake ever fills the whole board, `free` is empty, and `get` gives
//! `None`. That's right: there's no room left, and you win.

use snake::model::{COLS, Cell, ROWS};

use crate::step05_same_cell::same_cell;

pub fn random_free_cell(snake: &[Cell], random: f64) -> Option<Cell> {
    // TODO: replace this line.
    Some(Cell { col: 14, row: 7 })
}
