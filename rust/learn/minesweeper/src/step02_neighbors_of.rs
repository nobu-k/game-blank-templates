//! Step 2: find the neighbors
//!
//! The eight squares around a square are its neighbors, the ones on the
//! diagonals too. These are the neighbors of Cell { col: 4, row: 2 }:
//!
//! ```text
//!       (3, 1)  (4, 1)  (5, 1)
//!       (3, 2)    **    (5, 2)
//!       (3, 3)  (4, 3)  (5, 3)
//! ```
//!
//! Return a Vec of the neighbors that are on the board, in any order. The
//! board has size columns and size rows, numbered from 0. A square in a
//! corner has only 3 neighbors, and one along an edge has 5.
//!
//! Watch out: col and row are usize, and a usize can't be below 0. So
//! cell.col - 1 stops the program with "attempt to subtract with overflow"
//! when cell.col is 0. Make sure you never go there.
//!
//! Until step 4, the game uses this function to count the neighbors of every
//! revealed square, and shows that number on it. Right now there are none.

use minesweeper::model::Cell;

pub fn neighbors_of(cell: Cell, size: usize) -> Vec<Cell> {
    // TODO: replace this line.
    Vec::new()
}
