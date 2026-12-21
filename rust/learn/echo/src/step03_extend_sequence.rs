//! Step 3: add a random pad
//!
//! Each round, the sequence gets one pad longer. Give back the sequence with
//! one random pad pushed onto its end:
//!
//! ```text
//! extend_sequence(vec![2, 0], random)   --->   [2, 0, 1]  or  [2, 0, 3]  or …
//! ```
//!
//! This function gets the Vec itself, not a reference (&) to it. It owns the
//! sequence, so it may change it and give it back. `mut` in front of
//! `sequence` is what lets it change it.
//!
//! `random` is a random number that is at least 0 and always less than 1.
//! Multiply it by 4.0, and turn that into a whole number with `as usize`,
//! which drops the part after the decimal point: you get a whole number from
//! 0 to 3, a pad.
//!
//! ```text
//! random                       0.0     0.3     0.5     0.99
//! random * 4.0                 0.0     1.2     2.0     3.96
//! (random * 4.0) as usize      0       1       2       3
//! ```
//!
//! Right now the new pad is always pad 0, the red circle. Push your random
//! pad instead of the 0.

use echo::model::Pad;

pub fn extend_sequence(mut sequence: Vec<Pad>, random: f64) -> Vec<Pad> {
    // TODO: push a random pad instead of pad 0.
    sequence.push(0);
    sequence
}
