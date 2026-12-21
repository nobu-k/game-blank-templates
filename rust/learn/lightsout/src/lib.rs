//! Your Lights Out functions, one file per step. Open them in order:
//! src/step01_is_lit.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_is_lit;
pub mod step02_flip;
pub mod step03_neighbors_of;
pub mod step04_press;
pub mod step05_count_lit;
pub mod step06_is_solved;
pub mod step07_random_puzzle;
pub mod step08_chase_hint;

/// The game runs on these: your functions.
pub const RULES: lightsout::Rules = lightsout::Rules {
    is_lit: step01_is_lit::is_lit,
    flip: step02_flip::flip,
    neighbors_of: step03_neighbors_of::neighbors_of,
    press: step04_press::press,
    count_lit: step05_count_lit::count_lit,
    is_solved: step06_is_solved::is_solved,
    random_puzzle: step07_random_puzzle::random_puzzle,
    chase_hint: step08_chase_hint::chase_hint,
};
