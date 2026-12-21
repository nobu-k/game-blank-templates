//! Step 6: find the whole group
//!
//! This is the heart of the game, and the biggest step. Take your time!
//!
//! Right now this finds the tile at `start` and its matching neighbors. But
//! those have matching neighbors too, and so do those. Return a Vec of every
//! tile that can be reached this way, each of them once.
//!
//! One way to do it is with a second function, visit, that calls itself:
//!
//! ```text
//! fn visit(board: &Board, cell: Cell, group: &mut Vec<Tile>)
//!   1. Look up the tile at cell.
//!   2. If there is no tile, or group already contains it, stop: return.
//!   3. Push the tile onto group.
//!   4. Call visit for each of the cell's matching neighbors.
//! ```
//!
//! Then group_at makes an empty Vec, calls visit(board, start, &mut group),
//! and returns the group.
//!
//! A function that calls itself is called recursive. What would happen if
//! visit didn't check whether the tile is already in group? (If the program
//! stops with "stack overflow", that's what happened.)

use samegame::model::{Board, Cell, Tile};

use crate::step02_tile_at::tile_at;
use crate::step05_matching_neighbors::matching_neighbors;

pub fn group_at(board: &Board, start: Cell) -> Vec<Tile> {
    // TODO: replace all of this.
    let mut group = Vec::new();
    if let Some(tile) = tile_at(board, start) {
        group.push(tile);
        for neighbor in matching_neighbors(board, start) {
            if let Some(other) = tile_at(board, neighbor) {
                group.push(other);
            }
        }
    }
    group
}
