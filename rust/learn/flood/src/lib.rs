//! Your Flood functions, one file per step. Open them in order:
//! src/step01_color_at.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero)]

pub mod step01_color_at;
pub mod step02_neighbors_of;
pub mod step03_recolor;
pub mod step04_region;
pub mod step05_is_one_color;
pub mod step06_moves_left;
pub mod step07_region_size_after;
pub mod step08_best_color;
pub mod step09_random_board;

/// The game runs on these: your functions.
pub const RULES: flood::Rules = flood::Rules {
    color_at: step01_color_at::color_at,
    neighbors_of: step02_neighbors_of::neighbors_of,
    recolor: step03_recolor::recolor,
    region: step04_region::region,
    is_one_color: step05_is_one_color::is_one_color,
    moves_left: step06_moves_left::moves_left,
    region_size_after: step07_region_size_after::region_size_after,
    best_color: step08_best_color::best_color,
    random_board: step09_random_board::random_board,
};
