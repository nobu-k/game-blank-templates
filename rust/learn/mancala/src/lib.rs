//! Your Mancala functions, one file per step. Open them in order:
//! src/step01_pits_of.rs first. The guide beside the game says which one is
//! next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_pits_of;
pub mod step02_store_of;
pub mod step03_next_pit;
pub mod step04_sow;
pub mod step05_is_extra_turn;
pub mod step06_opposite_pit;
pub mod step07_capture;
pub mod step08_is_over;
pub mod step09_sweep;
pub mod step10_winner;
pub mod step11_choose_move;

/// The game runs on these: your functions.
pub const RULES: mancala::Rules = mancala::Rules {
    pits_of: step01_pits_of::pits_of,
    store_of: step02_store_of::store_of,
    next_pit: step03_next_pit::next_pit,
    sow: step04_sow::sow,
    is_extra_turn: step05_is_extra_turn::is_extra_turn,
    opposite_pit: step06_opposite_pit::opposite_pit,
    capture: step07_capture::capture,
    is_over: step08_is_over::is_over,
    sweep: step09_sweep::sweep,
    winner: step10_winner::winner,
    choose_move: step11_choose_move::choose_move,
};
