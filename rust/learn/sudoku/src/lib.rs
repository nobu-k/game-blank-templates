//! Your Sudoku functions, one file per step. Open them in order:
//! src/step01_row_of.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_row_of;
pub mod step02_col_of;
pub mod step03_box_of;
pub mod step04_set_value;
pub mod step05_toggle_mark;
pub mod step06_peers;
pub mod step07_conflicts;
pub mod step08_candidates;
pub mod step09_single_candidate;
pub mod step10_is_solved;
pub mod step11_solve;

/// The game runs on these: your functions.
pub const RULES: sudoku::Rules = sudoku::Rules {
    row_of: step01_row_of::row_of,
    col_of: step02_col_of::col_of,
    box_of: step03_box_of::box_of,
    set_value: step04_set_value::set_value,
    toggle_mark: step05_toggle_mark::toggle_mark,
    peers: step06_peers::peers,
    conflicts: step07_conflicts::conflicts,
    candidates: step08_candidates::candidates,
    single_candidate: step09_single_candidate::single_candidate,
    is_solved: step10_is_solved::is_solved,
    solve: step11_solve::solve,
};
