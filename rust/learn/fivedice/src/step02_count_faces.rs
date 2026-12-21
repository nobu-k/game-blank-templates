//! Step 2: count the faces
//!
//! Most rows on the score sheet depend on how many dice show each face.
//! Return seven numbers in which counts[face] is how many dice show that face:
//!
//! ```text
//! dice      [3, 1, 3, 6, 3]
//! counts    [0, 1, 0, 3, 0, 0, 1]
//! face       0  1  2  3  4  5  6
//! ```
//!
//! Three dice show a 3, so counts[3] is 3. No die ever shows 0, so counts[0]
//! stays 0: it's there so that counts[face] works for faces 1 to 6.
//!
//! A face is a u32, but Rust wants a usize to pick an item of an array:
//! counts[die as usize] turns the one into the other.
//!
//! Right now every count is 0, so the tray under the dice never notices that
//! some of them match.

pub fn count_faces(dice: &[u32]) -> [u32; 7] {
    let mut counts = [0; 7];
    // TODO: count the dice before you return the counts.
    counts
}
