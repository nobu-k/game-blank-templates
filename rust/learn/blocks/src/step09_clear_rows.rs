//! Step 9: clear full rows
//!
//! This is the biggest step. Take your time!
//!
//! Return the well without the rows whose numbers are in `rows`, with
//! everything above them moved down. The well has to keep its 20 rows, so put
//! as many new empty rows on top as you took out. Here `rows` is [17, 19]:
//!
//! ```text
//! row 16   . . . . . . . . . .                . . . . . . . . . .
//! row 17   L L L I I I I T T T    clear_rows   . . . . . . . . . .
//! row 18   L Z Z . O O J J J T      --->       . . . . . . . . . .
//! row 19   S S T T T O O J Z Z                L Z Z . O O J J J T
//! ```
//!
//! One way to do it:
//!
//! ```text
//! 1. Remember how many rows there are: let total = well.len();
//! 2. Keep the rows that don't have to go, in a new Vec:
//!    for (index, row) in well.into_iter().enumerate() { ... }
//!    rows.contains(&index) tells you whether a row has to go.
//! 3. Make a Vec of empty rows, with a loop that runs once for every row
//!    that went: total - kept.len() times. One empty row is
//!    vec![None; COLS as usize].
//! 4. Add the kept rows after the empty ones: cleared.extend(kept);
//! ```
//!
//! `into_iter()` takes the rows out of `well` one by one, so you don't have to
//! copy them. That's fine: this function owns the well.
//!
//! Right now this gives the well back as it was, so full rows flash but stay.

use blocks::model::{COLS, Well};

pub fn clear_rows(well: Well, rows: &[usize]) -> Well {
    // TODO: take out the rows, and add empty ones on top.
    well
}
