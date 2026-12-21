//! Step 9: rate the game
//!
//! When the game ends, the panel over the board rates it, from the number of
//! pegs left and whether there's a peg in the center hole:
//!
//! ```text
//! pegs left               rating
//! 1, in the center        "Perfect!"
//! 1, anywhere else        "Excellent"
//! 2                       "Very good"
//! 3 or 4                  "Good"
//! 5 or more               "Keep trying"
//! ```
//!
//! Return the rating. Right now every game gets "Game over". A &'static str is
//! text written right into the program, like these: return "Perfect!"; works.
//!
//! Careful: with two pegs left, one of them may be in the center. That's
//! still "Very good".

pub fn rating_for(pegs: usize, peg_in_center: bool) -> &'static str {
    // TODO: replace this line.
    "Game over"
}
