//! Step 8: score every row
//!
//! The sheet asks this function what the dice would score in each empty row,
//! and writes it down when you pick one. Ones to Sixes and Chance work
//! already. The six rows in between score 0 for now.
//!
//! Each of them scores only when the dice make it, and 0 otherwise:
//!
//! ```text
//! category                  the dice make it when         points
//! Category::ThreeKind       has_of_a_kind(&counts, 3)     all the dice added up
//! Category::FourKind        has_of_a_kind(&counts, 4)     all the dice added up
//! Category::FullHouse       is_full_house(&counts)        25
//! Category::SmallStraight   longest_run(dice) is 4 or 5   30
//! Category::LargeStraight   longest_run(dice) is 5        40
//! Category::FiveKind        has_of_a_kind(&counts, 5)     50
//! ```
//!
//! Add an arm to the match for each of them, with the condition after the
//! pattern. Keep the _ => 0 at the end: it's what a row scores when the dice
//! don't make it, because the match goes on to the next arm when a condition
//! is false.
//!
//! So [2, 5, 2, 5, 5] scores 25 as a full house and 19 as three of a kind,
//! but 0 as four of a kind.

use fivedice::model::Category;

use crate::step02_count_faces::count_faces;
use crate::step03_sum_of_dice::sum_of_dice;
use crate::step04_upper_score::upper_score;
use crate::step05_has_of_a_kind::has_of_a_kind;
use crate::step06_is_full_house::is_full_house;
use crate::step07_longest_run::longest_run;

pub fn score_for(category: Category, dice: &[u32]) -> u32 {
    let counts = count_faces(dice);
    match category {
        Category::Ones => upper_score(dice, 1),
        Category::Twos => upper_score(dice, 2),
        Category::Threes => upper_score(dice, 3),
        Category::Fours => upper_score(dice, 4),
        Category::Fives => upper_score(dice, 5),
        Category::Sixes => upper_score(dice, 6),
        Category::Chance => sum_of_dice(dice),
        // TODO: score the other six rows here.
        _ => 0,
    }
}
