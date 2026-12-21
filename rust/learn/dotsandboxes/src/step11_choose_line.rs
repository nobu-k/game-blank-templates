//! Step 11: take what's on offer
//!
//! This picks the line the computer draws on Medium. The code below picks a
//! random safe line, or any free line when no line is safe. But when you leave
//! a box with three sides, the computer doesn't take it. Make it take boxes
//! first:
//!
//!   1. Find the free lines that complete a box: the ones for which your
//!      completed_by doesn't return an empty Vec.
//!   2. If there are any, pick one of them. If there are none, pick from the
//!      safe lines as below, and if there are none of those either, from all
//!      free lines.
//!
//! `random` is a number from 0 up to, but not including, 1. So
//! `(random * choices.len() as f64) as usize` is a random place in
//! `choices`, and `choices.get(place)` gives Some(&line) there. Once every
//! line is drawn, the Vecs are empty, and get gives None.

use dotsandboxes::model::{GameState, Line};

use crate::step02_all_lines::all_lines;
use crate::step03_is_drawn::is_drawn;
use crate::step06_completed_by::completed_by;
use crate::step10_safe_lines::safe_lines;

pub fn choose_line(state: &GameState, random: f64) -> Option<Line> {
    // TODO: take a box whenever a line completes one.
    let (lines, size) = (&state.lines, state.size);
    let free: Vec<Line> = all_lines(size).into_iter().filter(|&line| !is_drawn(lines, line)).collect();
    let safe = safe_lines(lines, size);
    let choices = if !safe.is_empty() { safe } else { free };
    choices.get((random * choices.len() as f64) as usize).copied()
}
