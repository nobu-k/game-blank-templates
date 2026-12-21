//! Step 5: count the runs
//!
//! This is the heart of the game, and the biggest step. Take your time!
//!
//! A clue doesn't only say how many squares of a line are filled. It gives the
//! length of each run of filled squares in a row, in order:
//!
//! ```text
//! # # . # . . # # #      2 1 3
//! . # # # # . . . .      4
//! . x . . . . . . .      (none: the game shows a 0)
//! ```
//!
//! Right now this counts all the filled squares of a line together, so the
//! first line gets the clue 6 instead of 2 1 3. Return a Vec of the lengths of
//! the runs instead: vec![2, 1, 3] for the first line, vec![4] for the second
//! one and an empty Vec for the third one. A crossed out square isn't filled,
//! so it ends a run just like an empty one.
//!
//! One way to do it:
//!
//!   1. Make an empty Vec for the runs, let mut runs = Vec::new();, and a
//!      counter for the run you're in, let mut run = 0;.
//!   2. Go through the marks of the line one by one with for mark in line:
//!        - If the mark is filled (*mark == Mark::Filled), add 1 to run.
//!        - If it isn't, and run is more than 0, a run has just ended. Put
//!          it at the end of the Vec with runs.push(run), and set run back
//!          to 0.
//!   3. After the loop, a run may still be going: one that reaches the end
//!      of the line. If run is more than 0, push it too.
//!   4. Return runs.
//!
//! What would go wrong without point 3?

use nonogram::model::{Clue, Mark};

pub fn runs_of(line: &[Mark]) -> Clue {
    // TODO: replace all of this.
    let filled = line.iter().filter(|mark| **mark == Mark::Filled).count();
    if filled > 0 { vec![filled] } else { Vec::new() }
}
