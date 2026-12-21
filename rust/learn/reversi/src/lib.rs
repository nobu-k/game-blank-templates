//! Your Reversi functions, one file per step. Open them in order:
//! src/step01_piece_at.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_piece_at;
pub mod step02_next_cell;
pub mod step03_place_discs;
pub mod step04_flips_in_direction;
pub mod step05_flips_for;
pub mod step06_legal_moves;
pub mod step07_count_discs;
pub mod step08_next_player;
pub mod step09_most_flips;
pub mod step10_square_value;

/// The game runs on these: your functions.
pub const RULES: reversi::Rules = reversi::Rules {
    piece_at: step01_piece_at::piece_at,
    next_cell: step02_next_cell::next_cell,
    place_discs: step03_place_discs::place_discs,
    flips_in_direction: step04_flips_in_direction::flips_in_direction,
    flips_for: step05_flips_for::flips_for,
    legal_moves: step06_legal_moves::legal_moves,
    count_discs: step07_count_discs::count_discs,
    next_player: step08_next_player::next_player,
    most_flips: step09_most_flips::most_flips,
    square_value: step10_square_value::square_value,
};
