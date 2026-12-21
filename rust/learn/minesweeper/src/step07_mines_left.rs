//! Step 7: count down the mines
//!
//! The Mines number at the top of the window says how many mines you still
//! have to find. It's mine_count, the number of mines on the board, minus the
//! number of flags. Right now flags don't count.
//!
//! Count every flag, also the ones that are wrong: the game won't tell you
//! which ones those are! So there can be more flags than mines, and then the
//! answer is below 0. That's why it's an i32.

use minesweeper::model::Board;

pub fn mines_left(board: &Board, mine_count: usize) -> i32 {
    // TODO: subtract the flags.
    mine_count as i32
}
