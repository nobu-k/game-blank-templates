//! Step 1: look at a square
//!
//! The board is an array of 8 rows, from the top down. Each row is an array
//! of 8 squares, from left to right. A square holds Some(Player::Yellow),
//! Some(Player::Purple), or None while it's empty. Here is the board a game
//! starts with, with Y for yellow and P for purple:
//!
//! ```text
//!          col 0 1 2 3 4 5 6 7
//! row 0        . . . . . . . .
//! row 1        . . . . . . . .
//! row 2        . . . . . . . .
//! row 3        . . . P Y . . .
//! row 4        . . . Y P . . .
//! row 5        . . . . . . . .
//! row 6        . . . . . . . .
//! row 7        . . . . . . . .
//! ```
//!
//! So board[3] is row 3, and board[3][4] is the square in column 4 of that
//! row. It holds Some(Player::Yellow). The row comes first!
//!
//! A cell such as Cell { col: 4, row: 3 } names a square: cell.col is its
//! column and cell.row its row. They are i32 numbers, which can be negative,
//! and an array wants a usize to look up: cell.row as usize turns one into
//! the other.
//!
//! Return what the square at `cell` holds. Watch out: later steps ask about
//! cells off the board too, such as Cell { col: 8, row: 3 } or
//! Cell { col: 2, row: -1 }. Return None for those, and don't panic. Looking
//! up board[8] panics ("index out of bounds"), and so does board[-1 as usize],
//! so check that the row and the column are on the board before you look.
//!
//! The board on the screen asks this function about each square. Right now
//! it always returns None, so the board looks empty.

use reversi::model::{Board, Cell, Player, SIZE};

pub fn piece_at(board: &Board, cell: Cell) -> Option<Player> {
    // TODO: replace this line.
    None
}
