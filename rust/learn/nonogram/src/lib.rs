//! Your Nonogram functions, one file per step. Open them in order:
//! src/step01_cell_at.rs first. The guide beside the game says which one is
//! next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused, clippy::len_zero)]

pub mod step01_cell_at;
pub mod step02_next_mark;
pub mod step03_row_of;
pub mod step04_column_of;
pub mod step05_runs_of;
pub mod step06_line_done;
pub mod step07_is_solved;
pub mod step08_paint_line;
pub mod step09_random_picture;

/// The game runs on these: your functions.
pub const RULES: nonogram::Rules = nonogram::Rules {
    cell_at: step01_cell_at::cell_at,
    next_mark: step02_next_mark::next_mark,
    row_of: step03_row_of::row_of,
    column_of: step04_column_of::column_of,
    runs_of: step05_runs_of::runs_of,
    line_done: step06_line_done::line_done,
    is_solved: step07_is_solved::is_solved,
    paint_line: step08_paint_line::paint_line,
    random_picture: step09_random_picture::random_picture,
};
