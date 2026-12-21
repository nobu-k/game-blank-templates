//! Step 4: lock a piece in place
//!
//! When a piece can't fall any further, it becomes part of the well. Return
//! the well with the piece's shape on each of the piece's cells:
//!
//! ```text
//! . . . . .                      . . . . .
//! . . # . .     lock_piece       . . T . .
//! . # # # .       --->           . T T T .
//! L L . . O                      L L . . O
//! ```
//!
//! This function gets the well itself, not a reference (&) to it. It owns the
//! well, so it may change it and give it back: write `mut well` in the first
//! line, so Rust lets you change it. Then set the squares, with a loop over
//! `cells_of(piece)`: `well[cell.row as usize][cell.col as usize] = Some(piece.shape);`
//!
//! Right now this gives the well back as it was, so a piece vanishes when it
//! lands.

use blocks::model::{Piece, Well};

use crate::step02_cells_of::cells_of;

pub fn lock_piece(well: Well, piece: Piece) -> Well {
    // TODO: put the piece's blocks in the well.
    well
}
