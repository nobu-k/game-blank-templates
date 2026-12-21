//! Step 8: notice the end of the game
//!
//! The game is over when no arrow can change the board. Return true while
//! some move still would, and false when none would.
//!
//! Think about it before you write code:
//!
//!   - When there is an empty square, some tile can always slide into it.
//!   - When the board is full, nothing can slide. Only a merge can change
//!     it, and every merge scores points.
//!
//! So:
//!
//!   1. If empty_cells finds any square, return true.
//!   2. If move_left(board) scores points, two tiles in a row can merge:
//!      true.
//!   3. Turn the board with rotate, and the columns become rows. If
//!      move_left scores points on that, two tiles in a column can merge:
//!      true.
//!   4. Otherwise, return false.
//!
//! Right now this always says true, so a full board that is stuck just sits
//! there.

use doubles::model::Board;

use crate::step01_empty_cells::empty_cells;
use crate::step05_move_left::move_left;
use crate::step06_rotate::rotate;

pub fn can_move(board: &Board) -> bool {
    // TODO: replace this line.
    true
}
