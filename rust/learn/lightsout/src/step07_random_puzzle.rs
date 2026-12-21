//! Step 7: make a new puzzle
//!
//! Right now every puzzle has all its lights on. Make a different one for
//! every game instead.
//!
//! Turning random lights on won't do: on a 5 × 5 board, three out of four of
//! those puzzles can't be solved at all. So do what the game's makers do:
//! start with a dark board and press random lights. Pressing the same lights
//! again switches every light off, so each puzzle has a solution.
//!
//! ```text
//! 1. Make a dark board, with size rows of size lights that are off:
//!        let mut board = vec![vec![false; size]; size];
//! 2. Repeat presses times:
//!      - Pick a random column: a whole number from 0 up to, but not
//!        including, size.
//!      - Then pick a random row in the same way.
//!      - Press that light with your press, and keep the board it gives back.
//! 3. Return the board.
//! ```
//!
//! Call random() to get a random number: it is at least 0 and always less
//! than 1, such as 0.7316. Pick the column first and then the row, so the
//! checks get the same puzzle as you.

use lightsout::model::{Board, Cell};

use crate::step04_press::press;

pub fn random_puzzle(size: usize, presses: usize, random: &mut dyn FnMut() -> f64) -> Board {
    // TODO: replace this line.
    vec![vec![true; size]; size]
}
