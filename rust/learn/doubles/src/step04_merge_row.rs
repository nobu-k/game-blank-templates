//! Step 4: merge equal tiles
//!
//! Two equal tiles that slide into each other become one tile, worth double.
//! row has already been slid to the left by slide_row. Go along it from the
//! left: where a tile and the one to its right are equal, the left one
//! doubles and the right one becomes 0. Then slide the row again:
//!
//! ```text
//! [2, 2, 4, 0]  --->  [4, 0, 4, 0]  --- slide_row --->  [4, 4, 0, 0]
//! [2, 2, 2, 2]  --->  [4, 0, 4, 0]  --- slide_row --->  [4, 4, 0, 0]
//! ```
//!
//! A tile merges only once per move: in the first row, the new 4 doesn't
//! merge with the 4 beside it. Setting the right tile to 0 takes care of
//! that, because nothing matches a 0.
//!
//! Every merge scores the number of the new tile, so the first row is worth
//! 4 points and the second 4 + 4 = 8. Return the row and the points
//! together, as a MergedRow { row, points }.
//!
//!   1. Copy the row, so that you can change the copy:
//!      let mut result = row.to_vec();
//!   2. Make a variable for the points that starts at 0.
//!   3. Loop over the indexes from 0 up to the one before last: that's
//!      for index in 0..result.len() - 1. Where result[index] isn't 0 and
//!      equals result[index + 1]:
//!        - double result[index],
//!        - set result[index + 1] to 0,
//!        - add the doubled number to the points.
//!   4. Return MergedRow { row: slide_row(&result), points }.
//!
//! Right now nothing merges.

use doubles::model::MergedRow;

use crate::step03_slide_row::slide_row;

pub fn merge_row(row: &[u32]) -> MergedRow {
    // TODO: replace this line.
    MergedRow { row: row.to_vec(), points: 0 }
}
