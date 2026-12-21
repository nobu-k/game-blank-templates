//! Step 10: keep the codes that fit every answer
//!
//! Return the codes that could still be the hidden one: those that would have
//! given the same answers as the real code to every guess so far. The Possible
//! number at the top counts them.
//!
//! `history` has a Turn for every guess so far: the guess, and the answer it
//! got.
//!
//! ```text
//! Turn { guess: vec![0, 0, 1, 1], answer: Answer { right_place: 1, wrong_place: 0 } }
//! ```
//!
//! For each code in `codes`, pretend it's the hidden one: your
//! `answer(code, &turn.guess)` is what the game would have said. Keep the code
//! if that has the same `right_place` and the same `wrong_place` as
//! `turn.answer`, for every turn. Two Answers are == when both their numbers
//! are the same.
//!
//! Right now this keeps every code, so the Possible number never goes down.
//!
//! `history.iter().all(|turn| test)` is true when the test is true for every
//! turn. To keep a code, push a copy of it, `code.clone()`, onto a new Vec.

use codebreaker::model::{Code, Turn};

use crate::step07_answer::answer;

pub fn still_possible(codes: &[Code], history: &[Turn]) -> Vec<Code> {
    // TODO: replace this line.
    codes.to_vec()
}
