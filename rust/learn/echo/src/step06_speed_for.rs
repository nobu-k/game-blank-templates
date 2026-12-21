//! Step 6: speed up
//!
//! Return how many pads a second the game plays in round `round`. Round 1
//! plays 2 pads a second, and each round after it a quarter (0.25) more, but
//! never more than 4:
//!
//! ```text
//! round      1     2     3     4     5     …     9    10    20
//! speed    2.0  2.25   2.5  2.75   3.0     …   4.0   4.0   4.0
//! ```
//!
//! The round is the length of the sequence: in round 3, the game plays 3
//! pads.
//!
//! Right now every round plays 2 pads a second.

pub fn speed_for(round: usize) -> f64 {
    // TODO: replace this line.
    2.0
}
