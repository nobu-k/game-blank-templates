//! Your Echo functions, one file per step. Open them in order:
//! src/step01_pad_for_key.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_pad_for_key;
pub mod step02_is_round_complete;
pub mod step03_extend_sequence;
pub mod step04_is_correct_so_far;
pub mod step05_lit_pad_at;
pub mod step06_speed_for;
pub mod step07_best_after;

/// The game runs on these: your functions.
pub const RULES: echo::Rules = echo::Rules {
    pad_for_key: step01_pad_for_key::pad_for_key,
    is_round_complete: step02_is_round_complete::is_round_complete,
    extend_sequence: step03_extend_sequence::extend_sequence,
    is_correct_so_far: step04_is_correct_so_far::is_correct_so_far,
    lit_pad_at: step05_lit_pad_at::lit_pad_at,
    speed_for: step06_speed_for::speed_for,
    best_after: step07_best_after::best_after,
};
