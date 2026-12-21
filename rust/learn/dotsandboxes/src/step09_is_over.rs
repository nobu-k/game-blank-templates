//! Step 9: end the game
//!
//! The game is over when every line is drawn. Return true then, and false
//! while there are lines left to draw.
//!
//! `state.lines` holds the lines drawn so far, and `state.size` is the
//! number of boxes in a row. You have a function that lists every line of a
//! board that size.
//!
//! Right now this always says false. So when the last line is drawn, nobody
//! wins: the game waits for a line that can't be drawn.

use dotsandboxes::model::GameState;

use crate::step02_all_lines::all_lines;

pub fn is_over(state: &GameState) -> bool {
    // TODO: replace this line.
    false
}
