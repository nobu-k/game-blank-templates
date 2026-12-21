//! Step 2: click again
//!
//! Each click on a square changes its mark to the next one, round and round:
//!
//! ```text
//! Mark::Empty  --->  Mark::Filled  --->  Mark::Crossed
//!      ^                                       |
//!      +---------------------------------------+
//! ```
//!
//! Return the mark that comes after `mark`.
//!
//! Right now this always returns Mark::Filled, so a click can fill a square,
//! but can't change it once it's filled.

use nonogram::model::Mark;

pub fn next_mark(mark: Mark) -> Mark {
    // TODO: replace this line.
    Mark::Filled
}
