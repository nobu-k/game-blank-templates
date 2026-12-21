//! Step 9: remember the best game
//!
//! When you win, the game asks this function for the new best score. best is
//! the fewest turns a game at this size was won in so far, or None if none was
//! won yet. turns is how many turns this game took.
//!
//! Return the new best score: the smaller of the two numbers, or turns if
//! best is None.
//!
//! ```text
//! best_after(None, 20)       --->   Some(20)    the first win is the best so far
//! best_after(Some(15), 20)   --->   Some(15)
//! best_after(Some(15), 12)   --->   Some(12)    a new best!
//! ```
//!
//! Right now it returns best, so the best score never changes.

pub fn best_after(best: Option<u32>, turns: u32) -> Option<u32> {
    // TODO: replace this line.
    best
}
