//! Step 3: paint the region
//!
//! Picking a color paints every square of your region in that color. Return
//! the board with each cell in cells in the color color. Every other square
//! keeps its color:
//!
//! ```text
//!     board      cells                         result
//!     0 0 1      Cell { col: 0, row: 0 }       3 3 1
//!     2 0 1      Cell { col: 1, row: 0 }  -->  2 3 1
//!     2 2 1      Cell { col: 1, row: 1 }       2 2 1
//!                color: 3
//! ```
//!
//! The function gets the board itself, not a reference to it: it owns the
//! board, so it may change it and give it back. The game hands it a copy, so
//! Restart can still go back to the board the game started with.
//!
//! Right now this returns the board as it is, so picking a color does nothing.

use flood::model::{Board, Cell};

pub fn recolor(board: Board, cells: &[Cell], color: u8) -> Board {
    // TODO: replace this line.
    board
}
