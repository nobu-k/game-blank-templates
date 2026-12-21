//! Step 7: take the boxes
//!
//! The game calls this when the player whose turn it is, `state.turn`, draws
//! `line`. Return the game after that line, with
//!
//!   - lines: the old lines and `line`. The code below does that already.
//!   - owners: every box that the line completes belongs to the player now.
//!   - turn: the same player if the line completed a box, because they draw
//!     again. Otherwise the other player.
//!
//! `state.owners` is a Vec of rows, and each row a Vec of owners:
//! `state.owners[row][col]` is Some(Player::Blue), Some(Player::Red), or None
//! if nobody has that box.
//!
//! This function gets the state itself, not a reference (&) to it: it owns
//! the state, so it may change it and give it back. `let mut state = state;`
//! lets you change it.
//!
//!   1. Find the boxes that the line completes with your completed_by. Do
//!      that first: once the line is in state.lines, those boxes have four
//!      sides, and completed_by won't find them.
//!   2. Give each of those boxes to the player. Rows and columns count from
//!      0 like the places in a Vec, but they're i32, and a Vec wants a usize:
//!      `state.owners[b.row as usize][b.col as usize] = Some(state.turn);`
//!   3. Add the line to state.lines, as the code below does.
//!   4. Work out whose turn it is next, and return the state.
//!
//! Right now the line is drawn, but nobody gets any boxes, and the turn always
//! goes to the other player.

use dotsandboxes::model::{GameState, Line, Player};

use crate::step06_completed_by::completed_by;

pub fn draw_line(state: GameState, line: Line) -> GameState {
    // TODO: give the player the boxes the line completes, and another turn.
    let mut state = state;
    state.lines.push(line);
    state.turn = if state.turn == Player::Blue { Player::Red } else { Player::Blue };
    state
}
