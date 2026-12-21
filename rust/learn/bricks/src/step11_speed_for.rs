//! Step 11: speed up
//!
//! Return how fast the ball goes on `level`, in units a second: 270 on level
//! 1, and 30 more on each level after it. But never more than 450, or nobody
//! could catch it:
//!
//! ```text
//! level       1       2       3    ...      7       8      20
//! speed   270.0   300.0   330.0    ...  450.0   450.0   450.0
//! ```
//!
//! `level` is a whole number, a u32: `level as f64` turns it into an f64,
//! so you can do sums with it and 30.0.
//!
//! Right now the ball goes 270 on every level.

pub fn speed_for(level: u32) -> f64 {
    // TODO: replace this line.
    270.0
}
