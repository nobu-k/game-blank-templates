//! Step 10: pay out
//!
//! After each round, your chips change by what this function returns: more
//! than 0 is chips you win, less than 0 chips you lose. Right now it's always
//! 0, so your chips never change.
//!
//! Return what bet brings in with this result:
//!
//! ```text
//! Outcome::Win       the bet:          10 for a bet of 10
//! Outcome::Lose      minus the bet:   -10
//! Outcome::Push      nothing:           0
//! Outcome::Natural   3 to 2:           15
//! ```
//!
//! 3 to 2 means 3 chips for every 2 you bet: bet * 3 / 2. When Rust divides
//! whole numbers, it drops what is left over, so a natural on a bet of 5 pays
//! 5 * 3 / 2, which is 15 / 2, which is 7. Multiply first: 5 / 2 * 3 would be
//! 2 * 3, only 6.

use twentyone::model::Outcome;

pub fn payout(bet: i32, result: Outcome) -> i32 {
    // TODO: replace this line.
    0
}
