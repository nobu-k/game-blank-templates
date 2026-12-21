//! Your Towers functions, one file per step. Open them in order:
//! src/step01_start_pegs.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero, clippy::let_and_return)]

pub mod step01_start_pegs;
pub mod step02_top_disc;
pub mod step03_move_disc;
pub mod step04_can_move;
pub mod step05_is_solved;
pub mod step06_fewest_moves;
pub mod step07_spare_of;
pub mod step08_solve;
pub mod step09_rating;

/// The game runs on these: your functions.
pub const RULES: towers::Rules = towers::Rules {
    start_pegs: step01_start_pegs::start_pegs,
    top_disc: step02_top_disc::top_disc,
    move_disc: step03_move_disc::move_disc,
    can_move: step04_can_move::can_move,
    is_solved: step05_is_solved::is_solved,
    fewest_moves: step06_fewest_moves::fewest_moves,
    spare_of: step07_spare_of::spare_of,
    solve: step08_solve::solve,
    rating: step09_rating::rating,
};
