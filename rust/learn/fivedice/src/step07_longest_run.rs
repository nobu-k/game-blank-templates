//! Step 7: find the longest run
//!
//! A straight is faces in a row, such as 2 3 4 5. Return how many faces in a
//! row the dice show, in the longest run you can make with them:
//!
//! ```text
//! [3, 1, 4, 2, 6]    4: 1 2 3 4
//! [6, 2, 5, 3, 4]    5: 2 3 4 5 6
//! [2, 3, 2, 3, 6]    2: 2 3
//! ```
//!
//! One way to do it:
//!
//! 1. Make two counters: let mut run = 0 and let mut longest = 0.
//! 2. Go through the faces from 1 to 6. For each face:
//!    - if a die shows it, the run grows by 1,
//!    - if not, the run is broken: it starts again from 0.
//!    - When the run is now longer than longest, it's the new longest.
//! 3. Return longest.
//!
//! Right now every run is 1 long, so the tray never sees a straight.

pub fn longest_run(dice: &[u32]) -> u32 {
    // TODO: find the longest run of faces in a row.
    1
}
