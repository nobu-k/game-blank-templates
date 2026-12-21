//! Step 4: find the neighbors
//!
//! Return a Vec of the four cells around this one: left, right, below and
//! above. The neighbors of Cell { col: 2, row: 3 } are:
//!
//! ```text
//!                (2, 4)
//!     (1, 3)       *       (3, 3)
//!                (2, 2)
//! ```
//!
//! The order doesn't matter. Some neighbors may be off the board, and that's
//! fine: your tile_at already says there is no tile there.

use samegame::model::Cell;

pub fn neighbors_of(cell: Cell) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
