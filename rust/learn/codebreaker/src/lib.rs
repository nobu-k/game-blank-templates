//! Your Code Breaker functions, one file per step. Open them in order:
//! src/step01_add_peg.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_add_peg;
pub mod step02_remove_peg;
pub mod step03_is_complete;
pub mod step04_random_code;
pub mod step05_exact_matches;
pub mod step06_color_counts;
pub mod step07_answer;
pub mod step08_is_solved;
pub mod step09_all_codes;
pub mod step10_still_possible;

/// The game runs on these: your functions.
pub const RULES: codebreaker::Rules = codebreaker::Rules {
    add_peg: step01_add_peg::add_peg,
    remove_peg: step02_remove_peg::remove_peg,
    is_complete: step03_is_complete::is_complete,
    random_code: step04_random_code::random_code,
    exact_matches: step05_exact_matches::exact_matches,
    color_counts: step06_color_counts::color_counts,
    answer: step07_answer::answer,
    is_solved: step08_is_solved::is_solved,
    all_codes: step09_all_codes::all_codes,
    still_possible: step10_still_possible::still_possible,
};
