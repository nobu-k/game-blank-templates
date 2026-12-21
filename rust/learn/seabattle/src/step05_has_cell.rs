//! Step 5: find a square in a list
//!
//! Return true if cells has a cell with the same column and row as cell,
//! and false if not.
//!
//! In some languages that takes care, because two things that look the same
//! can count as different. Not here: Cell derives PartialEq, so == compares
//! two cells by their col and their row, and Cell { col: 4, row: 5 } == Cell
//! { col: 4, row: 5 } is true. A slice's contains uses that ==.
//!
//! The game keeps a list of the squares each side fired at, and asks this
//! function whether a square is in it. Right now the answer is always no, so
//! you can waste shots on squares you fired at before, and the computer fires
//! at A1 over and over again.

use seabattle::model::Cell;

pub fn has_cell(cells: &[Cell], cell: Cell) -> bool {
    // TODO: replace this line.
    false
}
