//! Step 11: speed up
//!
//! Every ten rows you clear, the level goes up by one. Return how many rows a
//! second pieces fall at `level`: 1 at level 1, and half a row a second more
//! for every level after that, but never more than 10.
//!
//! ```text
//! level    1     2     3     4    ...    19    20    30
//! speed  1.0   1.5   2.0   2.5    ...  10.0  10.0  10.0
//! ```
//!
//! Right now pieces fall 1 row a second at every level.

pub fn speed_for(level: u32) -> f64 {
    // TODO: replace this line.
    1.0
}
