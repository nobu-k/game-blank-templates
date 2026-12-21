//! Step 13: undo a move
//!
//! state.present is the turn on the screen: its board and its score.
//! state.past is a Vec of all earlier turns, oldest first.
//!
//! Return the state one turn earlier:
//!
//!   - present is the last turn of past,
//!   - past no longer has that turn,
//!   - everything else is the same.
//!
//! If past is empty there is nothing to undo: return the state as it is.
//!
//! Like close_gaps, this function owns the state it gets, so it may change it
//! and give it back.

use samegame::model::GameState;

pub fn undo(state: GameState) -> GameState {
    // TODO: replace this line.
    state
}
