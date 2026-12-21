//! Step 10: undo
//!
//! history is a Vec of every board of this game, oldest first: the board you
//! started with, the board after the first jump, and so on. The last one is
//! the board on the screen.
//!
//! Return the history without its last board, so the one before it comes
//! back. But never take away the first board: when the history has only one,
//! return it as it is.
//!
//! undo gets the Vec itself, not a &Vec, so it may change it and hand it
//! back: the game gives it a copy. Every jump made a new board and left the
//! old one alone, so going back is only a matter of dropping the newest one.

use pegsolitaire::model::Board;

pub fn undo(history: Vec<Board>) -> Vec<Board> {
    // TODO: replace this line.
    history
}
