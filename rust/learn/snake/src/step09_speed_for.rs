//! Step 9: speed up
//!
//! Return how many cells a second a snake of `length` cells moves. Divide the
//! length by 3 and add 4, but never go faster than 12:
//!
//! ```text
//! length    3    6    9    12   ...   24    25    50
//! speed   5.0  6.0  7.0   8.0   ...  12.0  12.0  12.0
//! ```
//!
//! Right now the snake always moves 5 cells a second, however long it gets.

pub fn speed_for(length: usize) -> f64 {
    // TODO: replace this line.
    5.0
}
