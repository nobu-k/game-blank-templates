//! Step 10: take back a move
//!
//! state.present is the turn on the screen: its board and its score.
//! state.previous is the turn before the last move: Some(turn), or None at
//! the start of a game and right after an undo.
//!
//! Return the state in which:
//!
//!   - present is the turn that was in previous,
//!   - previous is None, so you can only take back one move,
//!   - everything else is the same.
//!
//! If previous is None, there is nothing to take back: return the state as
//! it is.
//!
//! This function owns the state it gets, so it may change it and give it
//! back. The board from before the move is still in previous, because none
//! of your functions ever changed a board it was lent: they all made new
//! ones.

use doubles::model::GameState;

pub fn undo(state: GameState) -> GameState {
    // TODO: replace this line.
    state
}
