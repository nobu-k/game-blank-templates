//! Step 9: make up a picture
//!
//! The hand-made pictures run out. Random puzzles never do: the game makes up
//! a picture of random squares, works out its clues with your functions, and
//! hides it for you to find.
//!
//! Return a grid of `size` rows, each a Vec of `size` marks. Make it row by
//! row from the top, and each row from left to right, the way you read. For
//! each square, call random() once: if it gives a number less than
//! FILL_CHANCE (that's 0.6), the square is Mark::Filled, and if not, it's
//! Mark::Empty.
//!
//! random() gives a number that is at least 0 and less than 1, such as 0.7316,
//! a different one each time. So about 6 squares in 10 are filled.
//!
//! Right now every square is filled, so a Random puzzle is a full square.

use nonogram::model::{FILL_CHANCE, Grid, Mark};

pub fn random_picture(size: usize, random: &mut dyn FnMut() -> f64) -> Grid {
    // TODO: replace this line.
    vec![vec![Mark::Filled; size]; size]
}
