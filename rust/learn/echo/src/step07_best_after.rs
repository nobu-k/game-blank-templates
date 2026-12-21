//! Step 7: remember the best score
//!
//! Your score is the longest sequence you repeated. When a game ends, the
//! game asks this function for the new best score. `best` is the best score
//! so far, and `score` is the score of the game that just ended.
//!
//! Return the higher of the two:
//!
//! ```text
//! best_after(0, 4)   --->   4     the first game
//! best_after(7, 4)   --->   7
//! best_after(7, 9)   --->   9     a new best!
//! ```
//!
//! Right now it returns `best`, so Best stays at 0.

pub fn best_after(best: u32, score: u32) -> u32 {
    // TODO: replace this line.
    best
}
