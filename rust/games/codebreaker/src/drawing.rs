//! Codes, answers and guesses as text, for the learner's checks and for tests.

use crate::model::{Code, Turn};
use crate::pegs::describe_code;

/// One code per line, sorted, because their order doesn't matter.
pub fn describe_codes(codes: &[Code]) -> String {
    let mut lines: Vec<String> = codes.iter().map(|code| format!("{code:?}")).collect();
    lines.sort();
    if lines.is_empty() { "an empty Vec".to_owned() } else { lines.join("\n") }
}

pub fn describe_history(history: &[Turn]) -> String {
    let lines: Vec<String> = history.iter().map(|turn| format!("{:?} got {:?}", turn.guess, turn.answer)).collect();
    if lines.is_empty() { "no guesses yet".to_owned() } else { lines.join("\n") }
}

/// The code and the guess in colors, so the numbers are easier to picture.
pub fn in_colors(code: &[usize], guess: &[usize]) -> String {
    format!("code:  {}\nguess: {}", describe_code(code), describe_code(guess))
}
