//! Step 5: eat
//!
//! The snake eats the food when its head is on the same cell as the food. To
//! find out, the game asks this function.
//!
//! Return `true` if `a` and `b` are in the same column and the same row.
//!
//! (`a == b` would work too: the `#[derive(PartialEq)]` above `struct Cell`
//! in the model tells Rust to compare cells field by field. Here you write
//! that comparison yourself.)
//!
//! Right now this always says no, so the snake slides right over the food.

use snake::model::Cell;

pub fn same_cell(a: Cell, b: Cell) -> bool {
    // TODO: replace this line.
    false
}
