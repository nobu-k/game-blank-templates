//! Step 5: go again
//!
//! When your last stone lands in your own store, you sow again. `last` is
//! where `player`'s last stone landed. Return true if that's `player`'s
//! store, and false otherwise.
//!
//! Right now this always says false, so the turn always passes.

use mancala::model::Player;

use crate::step02_store_of::store_of;

pub fn is_extra_turn(last: usize, player: Player) -> bool {
    // TODO: replace this line.
    false
}
