//! Step 9: deal a new board
//!
//! Right now every game starts with the same board of diagonal stripes. Make
//! a random one instead: size rows of size squares, each with a random color
//! from 0 up to, but not including, colors.
//!
//! random is a closure: call it with random() to get a random number. It is
//! at least 0.0 and always less than 1.0, such as 0.7316. Multiply it by
//! colors and round down: (random() * colors as f64) as u8.
//!
//! Fill the board row by row from the top, and each row from left to right,
//! so the checks get the same board as you.

use flood::model::Board;

pub fn random_board(size: usize, colors: u8, random: &mut dyn FnMut() -> f64) -> Board {
    // TODO: replace all of this.
    let mut board = Vec::new();
    for row in 0..size {
        let mut squares = Vec::new();
        for col in 0..size {
            squares.push(((col + row) / 2 % colors as usize) as u8);
        }
        board.push(squares);
    }
    board
}
