//! Step 2: find the gap
//!
//! The Vec stores the gap as a 0. The solved 15 Puzzle is this Vec:
//!
//! ```text
//! [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15, 0]
//! ```
//!
//! In drawings, like the ones in the guide beside the game, the gap is a dot:
//!
//! ```text
//!  1  2  3  4
//!  5  6  7  8
//!  9 10 11 12
//! 13 14 15  .
//! ```
//!
//! Return the index of the 0. The game asks this function where the gap is,
//! and leaves that place empty. Right now it always says 0, the top left
//! corner: so tile 1 is missing, and the real gap shows up as a tile with a 0.

pub fn find_gap(tiles: &[u8]) -> usize {
    // TODO: replace this line.
    0
}
