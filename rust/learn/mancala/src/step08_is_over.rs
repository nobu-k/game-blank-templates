//! Step 8: the end
//!
//! The game is over as soon as all six pits on one side are empty, on
//! either side. Return true then, and false while both players still have
//! stones in their pits. The stores don't count.
//!
//! Right now this always says false. So when one side runs out, the game
//! goes on, and gets stuck when that player has to sow.

use mancala::model::{Board, Player};

use crate::step01_pits_of::pits_of;

pub fn is_over(board: &Board) -> bool {
    // TODO: replace this line.
    false
}
