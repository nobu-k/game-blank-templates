//! Step 7: push off the wall
//!
//! Turn a piece that stands right next to a wall, and it often pokes out of
//! the well, so it can't turn. Players expect it to turn anyway, and slide
//! over a little to make room. That's called a wall kick.
//!
//! `piece` has just been turned. If it fits where it is, return Some(piece).
//! If not, try it 1 column to the left, then 1 to the right, then 2 to the
//! left, then 2 to the right, and return the first of these that fits. If
//! none does, return None: then the piece doesn't turn.
//!
//! One way: go through the array [0, -1, 1, -2, 2] with a for loop. Move the
//! piece that many columns with `move_piece`, and return the moved piece if
//! it `fits`. After the loop, return None.
//!
//! Right now this only tries the piece where it is, so it doesn't turn next to
//! a wall.

use blocks::model::{Piece, Well};

use crate::step01_move_piece::move_piece;
use crate::step02_cells_of::cells_of;
use crate::step03_fits::fits;

pub fn wall_kick(well: &Well, piece: Piece) -> Option<Piece> {
    // TODO: also try 1 and 2 columns to each side.
    if fits(well, &cells_of(piece)) {
        return Some(piece);
    }
    None
}
