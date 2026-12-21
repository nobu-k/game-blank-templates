//! Your Doubles functions, one file per step. Open them in order:
//! src/step01_empty_cells.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::let_and_return)]

pub mod step01_empty_cells;
pub mod step02_add_random_tile;
pub mod step03_slide_row;
pub mod step04_merge_row;
pub mod step05_move_left;
pub mod step06_rotate;
pub mod step07_move_tiles;
pub mod step08_can_move;
pub mod step09_highest_tile;
pub mod step10_undo;

/// The game runs on these: your functions.
pub const RULES: doubles::Rules = doubles::Rules {
    empty_cells: step01_empty_cells::empty_cells,
    add_random_tile: step02_add_random_tile::add_random_tile,
    slide_row: step03_slide_row::slide_row,
    merge_row: step04_merge_row::merge_row,
    move_left: step05_move_left::move_left,
    rotate: step06_rotate::rotate,
    move_tiles: step07_move_tiles::move_tiles,
    can_move: step08_can_move::can_move,
    highest_tile: step09_highest_tile::highest_tile,
    undo: step10_undo::undo,
};
