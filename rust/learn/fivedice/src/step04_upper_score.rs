//! Step 4: score Ones to Sixes
//!
//! The top half of the sheet has a row for each face. Ones scores the dice
//! that show 1, added up. Threes scores the dice that show 3, and so on:
//!
//! ```text
//! dice [3, 1, 3, 6, 3]
//!
//! Ones    1      one 1
//! Threes  9      three 3s
//! Fives   0      no 5s
//! Sixes   6      one 6
//! ```
//!
//! Return the score for face, a number from 1 to 6. Right now the six rows
//! always score 0.
//!
//! Your count_faces from step 2 already knows how many dice show face.

use crate::step02_count_faces::count_faces;

pub fn upper_score(dice: &[u32], face: u32) -> u32 {
    // TODO: score the dice that show face.
    0
}
