//! Step 6: find the moves
//!
//! You may only put a disc on an empty square where it flips at least one of
//! the other player's discs. Return all those cells for `player`, row by row
//! from the top left.
//!
//! At the start, yellow has four moves, marked *:
//!
//! ```text
//! . . . * . . . .      row 2
//! . . * P Y . . .      row 3
//! . . . Y P * . .      row 4
//! . . . . * . . .      row 5
//! ```
//!
//! The dots on the board show this list, and the computer picks its moves
//! from it. Right now it holds every empty square, so you can play anywhere,
//! even where nothing flips.

use reversi::model::{Board, Cell, Player, SIZE};

use crate::step01_piece_at::piece_at;
use crate::step05_flips_for::flips_for;

pub fn legal_moves(board: &Board, player: Player) -> Vec<Cell> {
    // TODO: keep only the cells where a disc of player flips something.
    let mut moves = Vec::new();
    for row in 0..SIZE as i32 {
        for col in 0..SIZE as i32 {
            let cell = Cell { col, row };
            if piece_at(board, cell).is_none() {
                moves.push(cell);
            }
        }
    }
    moves
}
