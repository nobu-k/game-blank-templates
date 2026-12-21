//! Step 2: move the snake
//!
//! The snake is a list of cells, head first and tail last:
//!
//! ```text
//! . . . . .     [Cell { col: 3, row: 1 },
//! . o o H .      Cell { col: 2, row: 1 },
//!                Cell { col: 1, row: 1 }]
//! ```
//!
//! To move it one cell, put a new head in front, on the next cell, and take the
//! tail away:
//!
//! ```text
//! . . . . .     [Cell { col: 4, row: 1 },
//! . . o o H      Cell { col: 3, row: 1 },
//!                Cell { col: 2, row: 1 }]
//! ```
//!
//! `snake` is a slice, `&[Cell]`: you can read it, but not change it. Return a
//! new Vec instead.
//!
//! Right now this puts the new head in front but keeps the tail, so the snake
//! leaves a trail behind it. `vec![head]` makes a Vec with only the head, and
//! `extend_from_slice(snake)` adds every cell of `snake` after it. Make it
//! every cell but the last.

use snake::model::{Cell, Direction};

use crate::step01_next_cell::next_cell;

pub fn move_snake(snake: &[Cell], direction: Direction) -> Vec<Cell> {
    // TODO: take the tail away.
    let mut moved = vec![next_cell(snake[0], direction)];
    moved.extend_from_slice(snake);
    moved
}
