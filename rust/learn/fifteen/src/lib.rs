//! Your 15 Puzzle functions, one file per step. Open them in order:
//! src/step01_cell_of.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_cell_of;
pub mod step02_find_gap;
pub mod step03_slide;
pub mod step04_can_slide;
pub mod step05_format_time;
pub mod step06_is_solved;
pub mod step07_shuffle;
pub mod step08_tile_for_arrow;
pub mod step09_slide_line;

/// The game runs on these: your functions.
pub const RULES: fifteen::Rules = fifteen::Rules {
    cell_of: step01_cell_of::cell_of,
    find_gap: step02_find_gap::find_gap,
    slide: step03_slide::slide,
    can_slide: step04_can_slide::can_slide,
    format_time: step05_format_time::format_time,
    is_solved: step06_is_solved::is_solved,
    shuffle: step07_shuffle::shuffle,
    tile_for_arrow: step08_tile_for_arrow::tile_for_arrow,
    slide_line: step09_slide_line::slide_line,
};
