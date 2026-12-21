//! Step 10: play with the keyboard
//!
//! The arrow keys move a cursor from card to card. The cards are numbered from
//! the top left, so on a table of 4 × 4 cards they are:
//!
//! ```text
//!           col 0  col 1  col 2  col 3
//!   row 0      0      1      2      3
//!   row 1      4      5      6      7
//!   row 2      8      9     10     11
//!   row 3     12     13     14     15
//! ```
//!
//! direction says which way to go: Move { col: 1, row: 0 } is one card to the
//! right, and Move { col: 0, row: -1 } one card up. size is the number of
//! cards in a row, 4 here. (move would be a nicer name than direction, but
//! Rust already uses that word for something else.)
//!
//! Return the number of the card you get to: one to the right of 5 is 6, and
//! one down from 5 is 9. At the edge, stay where you are: right of 3 is still
//! 3, not 4.
//!
//!   1. Work out the column and row of index. index % size is the column:
//!      % gives the remainder of a division. index / size is the row.
//!   2. Add direction.col to the column and direction.row to the row. They
//!      are i32, which can be below 0; a usize can't, so turn the column and
//!      row into i32 first, with as i32.
//!   3. If the new column or row is off the table (below 0, or size or more),
//!      return index.
//!   4. Otherwise, turn the column and row back into a number:
//!      row * size + col, and that into a usize with as usize.
//!
//! Right now the cursor can't move at all.

use memory::model::Move;

pub fn move_cursor(index: usize, direction: Move, size: usize) -> usize {
    // TODO: replace this line.
    index
}
