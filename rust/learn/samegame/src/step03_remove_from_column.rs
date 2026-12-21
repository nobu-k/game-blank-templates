//! Step 3: take tiles out of a column
//!
//! `column` holds tiles from bottom to top. `tiles` are the ones that have to
//! go. Some of them may be in other columns: ignore those.
//!
//! Return a new Vec with the tiles that stay, in the same order.
//!
//! You don't have to write any code to make tiles fall. Can you see why?
//! A tile's row is its place in the Vec, so when a tile below it is gone, its
//! row number goes down by itself.

use samegame::model::{Column, Tile};

pub fn remove_from_column(column: &[Tile], tiles: &[Tile]) -> Column {
    // TODO: replace this line.
    column.to_vec()
}
