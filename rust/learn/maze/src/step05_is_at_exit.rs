//! Step 5: find the way out
//!
//! You start in the top-left square, and the exit is the bottom-right one,
//! with the flag. Return true if `cell` is the exit of a maze `size` squares
//! wide and high, and false if it's any other square.
//!
//! What are the column and row of the bottom-right square? Look at step 3
//! again if you're not sure.
//!
//! Right now this always says no, so reaching the exit does nothing, and the
//! clock keeps running.

use maze::model::Cell;

pub fn is_at_exit(cell: Cell, size: usize) -> bool {
    // TODO: replace this line.
    false
}
