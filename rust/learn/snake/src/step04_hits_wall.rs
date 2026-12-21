//! Step 4: hit the walls
//!
//! The game calls this with the cell the snake's head moves to. Return `true`
//! if that cell is off the board, which means the snake hits a wall and the
//! game is over. Return `false` if the cell is on the board.
//!
//! The columns go from 0 to COLS - 1, which is 19, and the rows from 0 to
//! ROWS - 1, which is 14. Write COLS and ROWS rather than 20 and 15: then your
//! code still works if the board changes size.
//!
//! Right now the snake glides through the walls and off the board.

use snake::model::{COLS, Cell, ROWS};

pub fn hits_wall(cell: Cell) -> bool {
    // TODO: replace this line.
    false
}
