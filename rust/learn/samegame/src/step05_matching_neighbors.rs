//! Step 5: keep only the neighbors of the same color
//!
//! Return the neighbors of `cell` whose tile has the same color as the tile at
//! `cell`. Right now this returns every neighbor, whatever its color.
//!
//! You have already written the two functions you need: neighbors_of and
//! tile_at. Remember that tile_at can return None, both for the cell itself and
//! for a neighbor.

use samegame::model::{Board, Cell};

use crate::step02_tile_at::tile_at;
use crate::step04_neighbors_of::neighbors_of;

pub fn matching_neighbors(board: &Board, cell: Cell) -> Vec<Cell> {
    // TODO: keep only the neighbors with a matching tile.
    neighbors_of(cell)
}
