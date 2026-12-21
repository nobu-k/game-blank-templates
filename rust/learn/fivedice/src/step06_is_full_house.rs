//! Step 6: spot a full house
//!
//! A full house is three dice of one face and two of another. Return true if
//! counts shows one:
//!
//! ```text
//! dice      [2, 5, 2, 5, 5]
//! counts    [0, 0, 2, 0, 0, 3, 0]    a 3 and a 2: a full house
//!
//! dice      [5, 5, 5, 5, 5]
//! counts    [0, 0, 0, 0, 0, 5, 0]    not a full house
//! ```
//!
//! Five of a kind isn't a full house: the two faces must be different.
//!
//! Right now this always says no.

pub fn is_full_house(counts: &[u32]) -> bool {
    // TODO: look for a 3 and a 2 in the counts.
    false
}
