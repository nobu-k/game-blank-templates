//! Step 7: move every way
//!
//! Right now the left arrow moves the tiles left, and the right arrow turns
//! the board twice, moves it left and turns it back. Up and down still move
//! left. Make every arrow work.
//!
//! (This would be called move, but Rust keeps that word for itself.)
//!
//! Each quarter turn clockwise puts another edge of the board on the left:
//!
//! ```text
//! direction           turns before moving left
//! Direction::Left     0
//! Direction::Right    2
//! Direction::Down     ?
//! Direction::Up       ?
//! ```
//!
//! Work out the turns for Down and Up: after one turn, which edge of the
//! board is on the left? Then:
//!
//!   1. Turn the board that many times with rotate, in a loop.
//!   2. Move it left with move_left.
//!   3. Turn the new board back. Four turns make a whole turn, so turn it as
//!      many times as it takes to make four in all.
//!   4. Return the turned-back board and the points from move_left, as a
//!      Moved { board, points }.

use doubles::model::{Board, Direction, Moved};

use crate::step05_move_left::move_left;
use crate::step06_rotate::rotate;

pub fn move_tiles(board: &Board, direction: Direction) -> Moved {
    // TODO: replace all of this.
    if direction != Direction::Right {
        return move_left(board);
    }
    let moved = move_left(&rotate(&rotate(board)));
    Moved { board: rotate(&rotate(&moved.board)), points: moved.points }
}
