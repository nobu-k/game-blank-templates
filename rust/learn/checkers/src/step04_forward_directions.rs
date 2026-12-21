//! Step 4: know which way a piece goes
//!
//! Pieces move diagonally. A direction says where one diagonal step goes: how
//! many columns to the right, and how many rows down. Negative numbers go
//! left and up:
//!
//! ```text
//! Direction { col: -1, row: -1 }     up and to the left
//! Direction { col: 1, row: -1 }      up and to the right
//! Direction { col: -1, row: 1 }      down and to the left
//! Direction { col: 1, row: 1 }       down and to the right
//! ```
//!
//! A plain piece only goes forward, towards the other player's side: up for
//! yellow, down for blue. A king goes both ways.
//!
//! Return the directions that `piece` may go in: two for a plain piece, all
//! four for a king. The order doesn't matter. piece.player is Player::Yellow
//! or Player::Blue, and piece.is_king is true for a king. vec![a, b] makes a
//! Vec with a and b in it.
//!
//! When you pick up a piece, small arrows at its corners show these
//! directions. Right now the list is empty, so there are no arrows.

use checkers::model::{Direction, Piece, Player};

pub fn forward_directions(piece: Piece) -> Vec<Direction> {
    // TODO: replace this line.
    Vec::new()
}
