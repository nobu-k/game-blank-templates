//! Step 3: slide a row to the left
//!
//! When you press the left arrow key, every tile slides as far left as it
//! can go. One row at a time, that looks like this:
//!
//! ```text
//! [0, 2, 0, 4]   --->   [2, 4, 0, 0]
//! [2, 0, 0, 2]   --->   [2, 2, 0, 0]
//! ```
//!
//! The tiles keep their order, and the empty squares (the 0s) end up on the
//! right. Don't merge the two 2s yet: that's the next step.
//!
//! Return a new Vec of the same length.
//!
//! Right now this gives back the row as it is, so the arrows don't move
//! anything. For now, every arrow will slide the tiles to the left: the
//! other directions come later.

use doubles::model::Row;

pub fn slide_row(row: &[u32]) -> Row {
    // TODO: replace this line.
    row.to_vec()
}
