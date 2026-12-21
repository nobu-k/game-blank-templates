//! Step 3: look at a square
//!
//! Return what the square at `cell` holds: Some(piece), or None. The row
//! comes first: the square at Cell { col: 3, row: 5 } is board[5][3]. An
//! array wants a usize to look up, and cell.row is an i32: cell.row as usize
//! turns one into the other.
//!
//! Watch out: later steps ask about cells off the board too, such as
//! Cell { col: 8, row: 3 } or Cell { col: 2, row: -1 }. Return None for
//! those, and don't panic. Looking up board[8] panics ("index out of
//! bounds"), and so does board[-1 as usize], so check that the row and the
//! column are on the board before you look.
//!
//! The board draws its pieces by itself, but the rules of the game ask this
//! function what stands on a square. Right now it says that every square is
//! empty, so you can't pick up a piece.

use checkers::model::{Board, Cell, SIZE, Square};

pub fn piece_at(board: &Board, cell: Cell) -> Square {
    // TODO: replace this line.
    None
}
