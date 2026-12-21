//! Your Falling Blocks functions, one file per step. Open them in order:
//! src/step01_move_piece.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_move_piece;
pub mod step02_cells_of;
pub mod step03_fits;
pub mod step04_lock_piece;
pub mod step05_drop_distance;
pub mod step06_rotate;
pub mod step07_wall_kick;
pub mod step08_full_rows;
pub mod step09_clear_rows;
pub mod step10_score_for;
pub mod step11_speed_for;
pub mod step12_next_from_bag;

/// The game runs on these: your functions.
pub const RULES: blocks::Rules = blocks::Rules {
    move_piece: step01_move_piece::move_piece,
    cells_of: step02_cells_of::cells_of,
    fits: step03_fits::fits,
    lock_piece: step04_lock_piece::lock_piece,
    drop_distance: step05_drop_distance::drop_distance,
    rotate: step06_rotate::rotate,
    wall_kick: step07_wall_kick::wall_kick,
    full_rows: step08_full_rows::full_rows,
    clear_rows: step09_clear_rows::clear_rows,
    score_for: step10_score_for::score_for,
    speed_for: step11_speed_for::speed_for,
    next_from_bag: step12_next_from_bag::next_from_bag,
};
