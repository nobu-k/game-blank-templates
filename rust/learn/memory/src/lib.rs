//! Your Memory functions, one file per step. Open them in order:
//! src/step01_can_flip.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero, clippy::let_and_return)]

pub mod step01_can_flip;
pub mod step02_make_pairs;
pub mod step03_is_match;
pub mod step04_end_turn;
pub mod step05_shuffle;
pub mod step06_pairs_found;
pub mod step07_turns_taken;
pub mod step08_is_won;
pub mod step09_best_after;
pub mod step10_move_cursor;

/// The game runs on these: your functions.
pub const RULES: memory::Rules = memory::Rules {
    can_flip: step01_can_flip::can_flip,
    make_pairs: step02_make_pairs::make_pairs,
    is_match: step03_is_match::is_match,
    end_turn: step04_end_turn::end_turn,
    shuffle: step05_shuffle::shuffle,
    pairs_found: step06_pairs_found::pairs_found,
    turns_taken: step07_turns_taken::turns_taken,
    is_won: step08_is_won::is_won,
    best_after: step09_best_after::best_after,
    move_cursor: step10_move_cursor::move_cursor,
};
