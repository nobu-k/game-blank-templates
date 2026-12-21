//! Step 5: play the whole sequence
//!
//! The game plays the sequence one pad after the other, and each pad gets a
//! turn of the same length. At a speed of 1 pad a second, each turn takes one
//! second. A pad is lit for the first three quarters of its turn and dark for
//! the last quarter, so that the same pad twice in a row blinks twice. Here
//! is the sequence [2, 0, 0, 3] at that speed, one mark per quarter of a
//! second:
//!
//! ```text
//! seconds    0   1   2   3   4
//! lit pad    222.000.000.333.        (. means none)
//! ```
//!
//! The game asks this function many times a second which pad is lit
//! `seconds` after the playback began, at `speed` pads a second. Return
//! that pad, as `Some(pad)`, or `None` when none is lit: in a dark quarter,
//! or after the end.
//!
//! ```text
//! 1. Work out how many turns have gone by: seconds * speed. At 2.5 seconds
//!    and a speed of 1, that's 2.5 turns.
//! 2. Round that down with .floor(), and turn it into a usize with as usize:
//!    you have the place of the pad whose turn it is: 2, so sequence[2], the
//!    third pad.
//! 3. If that place is past the end of the sequence, return None.
//! 4. Subtract the place from the turns: 2.5 - 2.0 is 0.5, so this turn is
//!    half over. (place as f64 turns the place back into an f64.) If that is
//!    LIT_PART (0.75) or more, the pad has gone dark: return None.
//! 5. If not, return the pad at that place in the sequence.
//! ```
//!
//! Do step 3 before step 5: `sequence[place]` with a place past the end
//! stops the program with "index out of bounds".
//!
//! Right now the newest pad is lit for the whole playback, so you only see
//! the pad that was just added, and have to remember the others.

use echo::model::{LIT_PART, Pad};

pub fn lit_pad_at(sequence: &[Pad], seconds: f64, speed: f64) -> Option<Pad> {
    // TODO: light each pad in its turn.
    sequence.last().copied()
}
