//! Step 5: take the jumped peg off
//!
//! Return the board after the peg at from jumps to to.
//!
//! jump gets a Board, not a &Board: the board is its own, to change and hand
//! back. The game gives it a copy and keeps the old board, for Undo. The first
//! lines move the peg: the hole at from gets empty, and the one at to gets the
//! peg. (An index into a Vec is a usize, hence the as usize.)
//!
//! But the peg it jumps over stays where it is. Take it off: find its cell
//! with middle_of(from, to), and make that hole empty in next too.

use crate::step03_middle_of::middle_of;
use pegsolitaire::model::{Board, Cell};

pub fn jump(board: Board, from: Cell, to: Cell) -> Board {
    let mut next = board;
    next[from.row as usize][from.col as usize] = false;
    next[to.row as usize][to.col as usize] = true;
    // TODO: take the peg in between off the board.
    next
}
