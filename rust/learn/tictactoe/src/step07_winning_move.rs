//! Step 7: look one move ahead
//!
//! Return Some(square) with a square where `mark` would get three in a row
//! right away, or None if there is none:
//!
//! ```text
//! X X .        winning_move(&board, Mark::X) is Some(2)
//! O O .        winning_move(&board, Mark::O) is Some(5)
//! . . .
//! ```
//!
//! Try each empty square: put `mark` there and ask `winner` about the new
//! board. You wrote all the functions you need already.
//!
//! The computer on Medium asks this twice: first where O can win, and then
//! where X can win, so that it can block you there. Right now it never finds
//! a square, so Medium plays at random.

use tictactoe::model::{Board, Mark};

use crate::step01_place_mark::place_mark;
use crate::step03_empty_squares::empty_squares;
use crate::step05_winner::winner;

pub fn winning_move(board: &Board, mark: Mark) -> Option<usize> {
    // TODO: replace this line.
    None
}
