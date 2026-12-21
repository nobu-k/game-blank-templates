//! Your Five Dice functions, one file per step. Open them in order:
//! src/step01_roll_dice.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::let_and_return, clippy::match_single_binding)]

pub mod step01_roll_dice;
pub mod step02_count_faces;
pub mod step03_sum_of_dice;
pub mod step04_upper_score;
pub mod step05_has_of_a_kind;
pub mod step06_is_full_house;
pub mod step07_longest_run;
pub mod step08_score_for;
pub mod step09_upper_bonus;
pub mod step10_total_score;

/// The game runs on these: your functions.
pub const RULES: fivedice::Rules = fivedice::Rules {
    roll_dice: step01_roll_dice::roll_dice,
    count_faces: step02_count_faces::count_faces,
    sum_of_dice: step03_sum_of_dice::sum_of_dice,
    upper_score: step04_upper_score::upper_score,
    has_of_a_kind: step05_has_of_a_kind::has_of_a_kind,
    is_full_house: step06_is_full_house::is_full_house,
    longest_run: step07_longest_run::longest_run,
    score_for: step08_score_for::score_for,
    upper_bonus: step09_upper_bonus::upper_bonus,
    total_score: step10_total_score::total_score,
};
