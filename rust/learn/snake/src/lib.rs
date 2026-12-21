//! Your Snake functions, one file per step. Open them in order:
//! src/step01_next_cell.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_next_cell;
pub mod step02_move_snake;
pub mod step03_turn;
pub mod step04_hits_wall;
pub mod step05_same_cell;
pub mod step06_random_free_cell;
pub mod step07_move_or_grow;
pub mod step08_hits_itself;
pub mod step09_speed_for;

/// The game runs on these: your functions.
pub const RULES: snake::Rules = snake::Rules {
    next_cell: step01_next_cell::next_cell,
    move_snake: step02_move_snake::move_snake,
    turn: step03_turn::turn,
    hits_wall: step04_hits_wall::hits_wall,
    same_cell: step05_same_cell::same_cell,
    random_free_cell: step06_random_free_cell::random_free_cell,
    move_or_grow: step07_move_or_grow::move_or_grow,
    hits_itself: step08_hits_itself::hits_itself,
    speed_for: step09_speed_for::speed_for,
};
