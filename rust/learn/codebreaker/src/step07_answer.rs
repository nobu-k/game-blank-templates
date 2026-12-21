//! Step 7: answer a guess
//!
//! This is the rule that makes the game, and the hardest step. Take your time!
//!
//! Return the game's answer to `guess`: an Answer with two numbers.
//!
//!   - `right_place`: pegs of a right color in the right place (the dots)
//!   - `wrong_place`: pegs of a right color in the wrong place (the rings)
//!
//! A color counts only as often as it is in the code. Right now this gets that
//! wrong: it gives a ring to every peg whose color is anywhere in the code.
//!
//! ```text
//! code    red    blue   green  green
//! guess   blue   red    blue   blue
//! ```
//!
//! The code has one blue, so the three blues of the guess are worth only one
//! ring. With the ring for red, that makes 0 dots and 2 rings. Right now this
//! gives 4 rings.
//!
//! One way to do it right:
//!
//! ```text
//! 1. right_place is what your exact_matches gives.
//! 2. Count the colors of the code and of the guess with color_counts.
//! 3. For each color, the smaller of its two counts is how many pegs of that
//!    color are right. Add them up for all 6 colors:
//!
//!                 in the code   in the guess   right
//!         red          1              1           1
//!         blue         1              3           1
//!         green        2              0           0
//!                                               ---
//!                                                 2
//!
//! 4. That total has the pegs in the right place in it too. Take those away,
//!    and what's left is wrong_place.
//! ```
//!
//! `a.min(b)` gives the smaller of `a` and `b`. Make the result with
//! `Answer { right_place, wrong_place }`.

use codebreaker::model::Answer;

use crate::step05_exact_matches::exact_matches;
use crate::step06_color_counts::color_counts;

pub fn answer(code: &[usize], guess: &[usize]) -> Answer {
    // TODO: replace all of this.
    let in_code = color_counts(code);
    let mut wrong_place = 0;
    for (mine, theirs) in code.iter().zip(guess) {
        if theirs != mine && in_code[*theirs] > 0 {
            wrong_place += 1;
        }
    }
    Answer { right_place: exact_matches(code, guess), wrong_place }
}
