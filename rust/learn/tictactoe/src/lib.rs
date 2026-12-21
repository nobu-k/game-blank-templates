//! Your Tic-Tac-Toe functions, one file per step. Open them in order:
//! src/step01_place_mark.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_place_mark;
pub mod step02_next_mark;
pub mod step03_empty_squares;
pub mod step04_three_in_a_row;
pub mod step05_winner;
pub mod step06_is_full;
pub mod step07_winning_move;
pub mod step08_minimax;

/// The game runs on these: your functions.
pub const RULES: tictactoe::Rules = tictactoe::Rules {
    place_mark: step01_place_mark::place_mark,
    next_mark: step02_next_mark::next_mark,
    empty_squares: step03_empty_squares::empty_squares,
    three_in_a_row: step04_three_in_a_row::three_in_a_row,
    winner: step05_winner::winner,
    is_full: step06_is_full::is_full,
    winning_move: step07_winning_move::winning_move,
    minimax: step08_minimax::minimax,
};
