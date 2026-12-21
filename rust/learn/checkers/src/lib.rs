//! Your Checkers functions, one file per step. Open them in order:
//! src/step01_is_dark_square.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_is_dark_square;
pub mod step02_start_board;
pub mod step03_piece_at;
pub mod step04_forward_directions;
pub mod step05_simple_moves;
pub mod step06_jumps_from;
pub mod step07_apply_move;
pub mod step08_legal_moves;
pub mod step09_winner;
pub mod step10_count_pieces;
pub mod step11_choose_move;

/// The game runs on these: your functions.
pub const RULES: checkers::Rules = checkers::Rules {
    is_dark_square: step01_is_dark_square::is_dark_square,
    start_board: step02_start_board::start_board,
    piece_at: step03_piece_at::piece_at,
    forward_directions: step04_forward_directions::forward_directions,
    simple_moves: step05_simple_moves::simple_moves,
    jumps_from: step06_jumps_from::jumps_from,
    apply_move: step07_apply_move::apply_move,
    legal_moves: step08_legal_moves::legal_moves,
    winner: step09_winner::winner,
    count_pieces: step10_count_pieces::count_pieces,
    choose_move: step11_choose_move::choose_move,
};
