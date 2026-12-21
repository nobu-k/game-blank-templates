//! Step 7: grow
//!
//! Each time the snake eats, it grows one cell longer. The trick: on the move
//! that reaches the food, the snake keeps its tail.
//!
//! ```text
//! . . * .             . . H .
//! o o H .   Up --->   o o o .
//! ```
//!
//! Find the cell the head moves to. If the food is there, return the whole
//! snake with that cell in front. If not, move the snake as usual, with your
//! `move_snake`.
//!
//! Right now the snake always moves as usual, so it never grows.

use snake::model::{Cell, Direction};

use crate::step01_next_cell::next_cell;
use crate::step02_move_snake::move_snake;
use crate::step05_same_cell::same_cell;

pub fn move_or_grow(snake: &[Cell], direction: Direction, food: Cell) -> Vec<Cell> {
    // TODO: keep the tail when the head reaches the food.
    move_snake(snake, direction)
}
