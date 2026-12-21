//! Step 6: count each color
//!
//! Return how many times each color is in `pegs`, as a Vec of 6 numbers:
//! `counts[0]` is the number of reds, `counts[1]` the number of yellows, and
//! so on.
//!
//! ```text
//! color_counts(&[0, 2, 2, 5])   --->   [1, 0, 2, 0, 0, 1]
//!                                       one red, two blues, one white
//! ```
//!
//! Right now every count stays 0. Go through `pegs` with a loop, and for each
//! color in it, add 1 to that color's count.
//!
//! The game uses these counts to find the right colors in the wrong place.
//! With every count at 0, it never finds any.

pub fn color_counts(pegs: &[usize]) -> Vec<usize> {
    // TODO: count the colors in pegs.
    let counts = vec![0, 0, 0, 0, 0, 0];
    counts
}
