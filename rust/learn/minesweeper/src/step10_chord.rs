//! Step 10: clear around a number
//!
//! Say a square shows 2, and you have flagged two of its neighbors. Then its
//! other neighbors must be safe. Clicking the number reveals them all at once:
//!
//! ```text
//!     . . . .                     0 0 0 0
//!     . 1 . .        --->         0 1 1 1
//!     . . F .                     0 1 F .
//!     . . . .                     0 1 . .
//!
//!         chord(board, Cell { col: 1, row: 1 })
//! ```
//!
//! Return the board with every neighbor of cell revealed, the way
//! reveal_area reveals them, but only if:
//!
//! - the square at cell is revealed, and
//! - the number of flags among its neighbors is the same as its number.
//!
//! Otherwise return board as it is. If a flag is wrong, a mine gets revealed,
//! and the game is lost. That's the risk!

use minesweeper::model::{Board, Cell};

use crate::step02_neighbors_of::neighbors_of;
use crate::step04_count_mines_around::count_mines_around;
use crate::step05_reveal_area::reveal_area;

pub fn chord(board: Board, cell: Cell) -> Board {
    // TODO: replace this line.
    board
}
