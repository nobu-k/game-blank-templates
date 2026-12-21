//! Step 1: move a piece
//!
//! The well has 10 columns and 20 rows. Column 0 is on the left, and row 0 is
//! at the top, so rows count down the screen like lines of text.
//!
//! A piece is a struct like this one:
//!
//! ```text
//! Piece { shape: Shape::T, blocks: [...], col: 3, row: 0 }
//! ```
//!
//! Its four blocks sit in a small square box, and `col` and `row` say where
//! the box's top left corner is in the well. (You'll meet the blocks in the
//! next step.)
//!
//! Return the piece moved `dx` columns to the right and `dy` rows down. A
//! negative `dx` moves it to the left. The shape and the blocks stay as they
//! are.
//!
//! Right now this returns the piece where it was, so nothing falls and the
//! arrow keys do nothing. `Piece { col: ..., row: ..., ..piece }` makes a
//! new Piece with the col and row you write, and everything else copied from
//! `piece`.

use blocks::model::Piece;

pub fn move_piece(piece: Piece, dx: i32, dy: i32) -> Piece {
    // TODO: replace this line.
    piece
}
