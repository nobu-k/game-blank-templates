//! Step 2: find the top disc
//!
//! Only the disc on top of a peg can move. When you click a peg, it lifts the
//! disc this function finds.
//!
//! peg holds the discs on one peg, from the bottom up, so the disc on top is
//! the last one:
//!
//! ```text
//!       1
//!      222        [3, 2, 1]: the top disc is 1
//!     33333
//! ```
//!
//! Return the top disc. A peg can be empty, []: then return 0, which stands
//! for "no disc".
//!
//! (peg is a &[u32], a borrowed row of numbers: you can read it, get its
//! len() and its discs with peg[index], but not change it.)
//!
//! Right now this returns the first disc, the one at the bottom. Click the
//! left peg and watch the largest disc come out from under the others!

pub fn top_disc(peg: &[u32]) -> u32 {
    // TODO: replace this line.
    if peg.is_empty() { 0 } else { peg[0] }
}
