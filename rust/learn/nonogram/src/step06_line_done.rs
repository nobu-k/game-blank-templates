//! Step 6: check a line
//!
//! A line is done when the runs of its filled squares are exactly the numbers
//! of its clue, in the same order:
//!
//! ```text
//! line          its runs    clue       done?
//!
//! # # . # .     2 1         2 1        yes
//! # . # # .     1 2         2 1        no: the order is wrong
//! # # # x #     3 1         3          no: one run too many
//! # . . . .     1           1 1        no: one run too few
//! . x . x       (none)      (none)     yes
//! ```
//!
//! Return true if runs_of(line) holds the same numbers as `clue`, in the same
//! order, and false if it doesn't.
//!
//! Good news: == compares a Vec with a slice number by number, in order. So
//! vec![2, 1] == [2, 1] is true, and vec![2, 1] == [1, 2] is false.
//!
//! Right now this always returns false, so the numbers never turn grey.

use nonogram::model::Mark;

use crate::step05_runs_of::runs_of;

pub fn line_done(line: &[Mark], clue: &[usize]) -> bool {
    // TODO: replace this line.
    false
}
