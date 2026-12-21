//! Your Peg Solitaire functions, one file per step. Open them in order:
//! src/step01_is_on_board.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero, clippy::manual_range_contains, clippy::let_and_return)]

pub mod step01_is_on_board;
pub mod step02_peg_at;
pub mod step03_middle_of;
pub mod step04_can_jump;
pub mod step05_jump;
pub mod step06_jumps_from;
pub mod step07_pegs_left;
pub mod step08_any_jump_left;
pub mod step09_rating_for;
pub mod step10_undo;

/// The game runs on these: your functions.
pub const RULES: pegsolitaire::Rules = pegsolitaire::Rules {
    is_on_board: step01_is_on_board::is_on_board,
    peg_at: step02_peg_at::peg_at,
    middle_of: step03_middle_of::middle_of,
    can_jump: step04_can_jump::can_jump,
    jump: step05_jump::jump,
    jumps_from: step06_jumps_from::jumps_from,
    pegs_left: step07_pegs_left::pegs_left,
    any_jump_left: step08_any_jump_left::any_jump_left,
    rating_for: step09_rating_for::rating_for,
    undo: step10_undo::undo,
};
