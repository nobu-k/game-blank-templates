//! Step 2: find the cells of a piece
//!
//! `piece.blocks` lists where the piece's four blocks are in its box, counted
//! from the box's top left corner. A T piece's box is 3 by 3:
//!
//! ```text
//!     col 0 1 2
//! row 0   . # .     blocks: [Cell { col: 1, row: 0 }, Cell { col: 0, row: 1 },
//! row 1   # # #              Cell { col: 1, row: 1 }, Cell { col: 2, row: 1 }]
//! row 2   . . .
//! ```
//!
//! Return a Vec of the four cells of the well that the blocks are on. Add the
//! piece's col to each block's col, and the piece's row to each block's row.
//! With the box at col 3, row 5, the block Cell { col: 1, row: 0 } is on the
//! cell Cell { col: 4, row: 5 } of the well.
//!
//! Right now this returns only the box's corner, so every piece is a single
//! square.

use blocks::model::{Cell, Piece};

pub fn cells_of(piece: Piece) -> Vec<Cell> {
    // TODO: return a cell for each of the piece's blocks.
    vec![Cell {
        col: piece.col,
        row: piece.row,
    }]
}
