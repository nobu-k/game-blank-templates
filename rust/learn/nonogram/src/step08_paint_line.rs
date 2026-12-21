//! Step 8: paint a line
//!
//! Clicking squares one at a time takes long. Dragging is quicker: press on a
//! square, move along its row or its column, and every square on the way gets
//! the same mark. Whenever the mouse reaches a new square, the game asks this
//! function which cells to mark: the ones from `from`, where you pressed, to
//! `to`, where the mouse is now.
//!
//! The line stays straight. It goes along the row of `from` if `to` is more
//! columns away than rows, and along the column of `from` if not:
//!
//! ```text
//! . . . . .                  . . . . .
//! . F . . .                  . # # # .
//! . . . T .      --->        . . . . .
//! . . . . .                  . . . . .
//!
//! T is 2 columns and 1 row away from F, so the line goes along the row
//! of F, as far as the column of T.
//! ```
//!
//! Return a Vec of the cells of the line, `from` and the last one included,
//! such as Cell { col: 1, row: 1 }, Cell { col: 2, row: 1 } and
//! Cell { col: 3, row: 1 } here. Their order doesn't matter. Watch out: `to`
//! can be on the left of `from`, or above it.
//!
//! x.abs() is x without its minus sign, if it has one. a.min(b) is the smaller
//! of two numbers, and a.max(b) the bigger one. And a..=b goes from a up to
//! and including b.
//!
//! Right now this returns only `from`, so a click marks a square, but a drag
//! doesn't mark any more of them.

use nonogram::model::Cell;

pub fn paint_line(from: Cell, to: Cell) -> Vec<Cell> {
    // TODO: replace this line.
    vec![from]
}
