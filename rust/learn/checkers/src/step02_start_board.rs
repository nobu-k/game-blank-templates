//! Step 2: set up the pieces
//!
//! The board is an array of 8 rows, from the top down. Each row is an array
//! of 8 squares, from left to right. A square holds Some(piece), or None
//! while it's empty. A piece says whose it is, and whether it's a king:
//!
//! ```text
//! Piece { player: Player::Blue, is_king: false }
//! ```
//!
//! At the start, each player has 12 pieces on the dark squares of the three
//! rows on their side: blue at the top and yellow at the bottom. With b for a
//! blue piece and y for a yellow one:
//!
//! ```text
//!          col 0 1 2 3 4 5 6 7
//! row 0        . b . b . b . b
//! row 1        b . b . b . b .
//! row 2        . b . b . b . b
//! row 3        . . . . . . . .
//! row 4        . . . . . . . .
//! row 5        y . y . y . y .
//! row 6        . y . y . y . y
//! row 7        y . y . y . y .
//! ```
//!
//! The loops below already go over every square, row by row, but they put
//! None on each one. board[row as usize][col as usize] is the square in
//! column col of row row: the row comes first! (row and col are i32 numbers,
//! like a cell's, and an array wants a usize to look up: as usize turns one
//! into the other.) Change what goes on each square:
//!
//!   - a blue piece on a dark square in rows 0 to 2,
//!   - a yellow piece on a dark square in rows 5 to 7,
//!   - None everywhere else.
//!
//! Your is_dark_square tells you which squares are dark: is_dark_square(cell)
//! is true for the dark ones.
//!
//! Right now the board is empty.

use checkers::model::{Board, Cell, EMPTY_BOARD, Piece, Player, SIZE};

use crate::step01_is_dark_square::is_dark_square;

pub fn start_board() -> Board {
    let mut board = EMPTY_BOARD;
    for row in 0..SIZE as i32 {
        for col in 0..SIZE as i32 {
            let cell = Cell { col, row };
            // TODO: put a piece here on the dark squares of the first and last
            // three rows.
            board[row as usize][col as usize] = None;
        }
    }
    board
}
