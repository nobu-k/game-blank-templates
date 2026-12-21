//! Step 7: shuffle the tiles
//!
//! New game takes the solved puzzle and shuffles it with this function. Right
//! now it returns the tiles as they are, so every game starts out solved.
//!
//! Why not put the tiles in a random order? Because half of all orders can
//! never be solved, however hard you try! So make `moves` random slides
//! instead, the way you would mix up a real puzzle. Every slide can be undone,
//! so the puzzle can always be solved.
//!
//! ```text
//! 1. Start with let mut result = tiles;
//! 2. Repeat moves times:
//!      - Make a Vec of the indexes of every tile that can slide. Go
//!        through all the indexes of result: your can_slide knows.
//!      - Pick one of them at random: random() times the length of that
//!        Vec, rounded down, is a random place in it.
//!      - Slide it: result = slide(result, ...);
//! 3. Return result.
//! ```
//!
//! Each call of `random()` gives a new random number that is at least 0 and
//! always less than 1, such as 0.7316. The checks pass their own `random`, so
//! they know what to expect. `x as f64` turns a usize into an f64 you can
//! multiply with it, and `as usize` turns the f64 back, dropping everything
//! after the decimal point.

use fifteen::model::Tiles;

use crate::step03_slide::slide;
use crate::step04_can_slide::can_slide;

pub fn shuffle(tiles: Tiles, moves: usize, size: usize, random: &mut dyn FnMut() -> f64) -> Tiles {
    // TODO: replace this line.
    tiles
}
