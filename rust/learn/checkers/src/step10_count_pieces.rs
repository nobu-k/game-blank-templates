//! Step 10: count the pieces
//!
//! Return how many pieces each player has on the board, kings included. At
//! the start, that's:
//!
//! ```text
//! PieceCounts { yellow: 12, blue: 12 }
//! ```
//!
//! Look at every square of every row. Empty squares hold None: skip those.
//!
//! The numbers at the top of the game show this. Right now both are always 0.

use checkers::model::{Board, Piece, PieceCounts, Player};

pub fn count_pieces(board: &Board) -> PieceCounts {
    // TODO: replace this line.
    PieceCounts { yellow: 0, blue: 0 }
}
