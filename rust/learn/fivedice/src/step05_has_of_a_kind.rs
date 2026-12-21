//! Step 5: spot three or four of a kind
//!
//! counts comes from your count_faces. Return true if at least n dice show
//! the same face, whichever face that is:
//!
//! ```text
//! dice      [4, 4, 2, 4, 4]
//! counts    [0, 0, 1, 0, 4, 0, 0]
//!
//! has_of_a_kind(&counts, 3)    true: four 4s are three 4s and one more
//! has_of_a_kind(&counts, 4)    true
//! has_of_a_kind(&counts, 5)    false
//! ```
//!
//! Right now this asks whether some face shows on exactly n dice, so four 4s
//! don't count as three of a kind.

pub fn has_of_a_kind(counts: &[u32], n: u32) -> bool {
    // TODO: at least n, not exactly n.
    counts.contains(&n)
}
