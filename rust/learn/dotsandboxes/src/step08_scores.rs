//! Step 8: keep score
//!
//! `owners` has a row for each row of boxes, with the owner of each box:
//! Some(Player::Blue), Some(Player::Red), or None for a box that nobody has yet.
//!
//! ```text
//! [[Some(Blue), Some(Red), None],
//!  [Some(Blue), None,      None],        2 blue boxes and 2 red ones:
//!  [None,       None,      Some(Red)]]   Scores { blue: 2, red: 2 }
//! ```
//!
//! Return a Scores with the number of boxes each player has.
//!
//! Right now this says 0 for both, so the numbers at the top never change.

use dotsandboxes::model::{Owners, Player, Scores};

pub fn scores(owners: &Owners) -> Scores {
    // TODO: replace this line.
    Scores { blue: 0, red: 0 }
}
