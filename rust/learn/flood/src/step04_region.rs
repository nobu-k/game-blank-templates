//! Step 4: flood the region
//!
//! This is the heart of the game, and the biggest step. Take your time!
//!
//! Your region is the top-left square, together with every square you can
//! reach from it by stepping to a neighbor of the same color, again and again:
//!
//! ```text
//!     0 0 1 2          # # . .
//!     1 0 0 2          . # # .
//!     1 1 0 2   --->   . . # .        (# is in the region)
//!     2 0 0 0          . # # #
//! ```
//!
//! Right now this returns the corner and its neighbors of the same color, but
//! not their neighbors, and so on. So the region never gets further than one
//! step from the corner.
//!
//! Return a Vec of every cell in the region, each of them once. One way is
//! with a second function, visit, that calls itself:
//!
//! ```text
//! fn visit(board: &Board, cell: Cell, color: u8, cells: &mut Vec<Cell>)
//!   1. If the square at cell has another color than color, stop: return.
//!   2. If cells contains this cell already, stop too.
//!   3. Push the cell onto cells.
//!   4. Call visit for each of the cell's neighbors.
//! ```
//!
//! Then region makes an empty Vec, calls
//! visit(board, CORNER, color_at(board, CORNER), &mut cells), and returns cells.
//!
//! A function that calls itself is called recursive. What would happen if
//! visit didn't check whether cells contains the cell already? (If the
//! program stops with "stack overflow", that's what happened.)

use flood::model::{Board, CORNER, Cell};

use crate::step01_color_at::color_at;
use crate::step02_neighbors_of::neighbors_of;

pub fn region(board: &Board) -> Vec<Cell> {
    // TODO: replace all of this.
    let color = color_at(board, CORNER);
    let mut cells = vec![CORNER];
    for neighbor in neighbors_of(CORNER, board.len()) {
        if color_at(board, neighbor) == color {
            cells.push(neighbor);
        }
    }
    cells
}
