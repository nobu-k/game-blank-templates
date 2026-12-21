//! Step 5: pencil in a digit, or rub it out
//!
//! When you're not sure yet which digit goes in a cell, you can pencil in the
//! ones that might, in small print. `marks` is the Vec of them for one cell,
//! such as vec![2, 7].
//!
//! Return the marks with `digit` added if it isn't there, and without it if it
//! is. So typing a digit a second time rubs it out again:
//!
//! ```text
//! toggle_mark(vec![2, 7], 5)    gives vec![2, 7, 5]
//! toggle_mark(vec![2, 7], 7)    gives vec![2]
//! ```
//!
//! The order doesn't matter: the game always draws a 1 in the top left corner
//! of the cell, a 5 in the middle and a 9 in the bottom right corner.
//!
//! The function owns `marks`: the game gives it a clone of the cell's marks.
//! So you can change them and give them back, once you've said
//! `let mut marks = marks;`
//!
//! Right now this returns `marks` as they are, so pencilling does nothing.

use sudoku::model::Marks;

pub fn toggle_mark(marks: Marks, digit: u8) -> Marks {
    // TODO: replace this line.
    marks
}
