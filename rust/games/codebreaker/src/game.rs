//! The logic of Code Breaker as small functions, in the order in which the
//! exercises in learn/codebreaker build them up. Each is the solution to one exercise.

use crate::model::{Answer, CODE_LENGTH, COLORS, Code, Turn};

/// The guess with one more peg of color at the end, unless it is full.
/// It owns the guess, so it adds the peg in place and gives the guess back.
pub fn add_peg(mut guess: Code, color: usize) -> Code {
    if guess.len() < CODE_LENGTH {
        guess.push(color);
    }
    guess
}

/// The guess without its last peg. It owns the guess, so it takes the peg off in place.
pub fn remove_peg(mut guess: Code) -> Code {
    guess.pop();
    guess
}

/// Whether the guess has all its pegs, so it can be checked.
pub fn is_complete(guess: &[usize]) -> bool {
    guess.len() == CODE_LENGTH
}

/// A code of length random colors from 0 up to, but not including, colors.
/// Each call of random gives a number from 0 up to, but not including, 1.
pub fn random_code(length: usize, colors: usize, random: &mut dyn FnMut() -> f64) -> Code {
    (0..length).map(|_| (random() * colors as f64) as usize).collect()
}

/// How many places have the same color in the code and in the guess.
pub fn exact_matches(code: &[usize], guess: &[usize]) -> usize {
    code.iter().zip(guess).filter(|(mine, theirs)| mine == theirs).count()
}

/// How many times each color is in the list: counts[color].
pub fn color_counts(pegs: &[usize]) -> Vec<usize> {
    let mut counts = vec![0; COLORS];
    for &color in pegs {
        counts[color] += 1;
    }
    counts
}

/// The answer to a guess: pegs of a right color in the right place, and pegs
/// of a right color in the wrong place. A color counts only as often as it is
/// in the code.
pub fn answer(code: &[usize], guess: &[usize]) -> Answer {
    let right_place = exact_matches(code, guess);
    let in_code = color_counts(code);
    let in_guess = color_counts(guess);
    let right_color: usize = (0..COLORS).map(|color| in_code[color].min(in_guess[color])).sum();
    Answer { right_place, wrong_place: right_color - right_place }
}

/// Whether the answer means the code is cracked.
pub fn is_solved(answer: Answer) -> bool {
    answer.right_place == CODE_LENGTH
}

/// Every code of length pegs with colors from 0 up to colors, each once.
pub fn all_codes(length: usize, colors: usize) -> Vec<Code> {
    let mut codes: Vec<Code> = vec![Vec::new()];
    for _ in 0..length {
        let mut longer = Vec::new();
        for code in &codes {
            for color in 0..colors {
                let mut next = code.clone();
                next.push(color);
                longer.push(next);
            }
        }
        codes = longer;
    }
    codes
}

/// The codes that could still be the hidden one: those that would have given
/// the same answer to every guess so far.
pub fn still_possible(codes: &[Code], history: &[Turn]) -> Vec<Code> {
    codes.iter().filter(|code| history.iter().all(|turn| answer(code, &turn.guess) == turn.answer)).cloned().collect()
}
