//! Your Four in a Row functions, one file per step. Open them in order:
//! src/step01_lowest_empty_row.rs first. The guide beside the game says
//! which one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_lowest_empty_row;
pub mod step02_drop_disc;
pub mod step03_next_disc;
pub mod step04_valid_columns;
pub mod step05_line_of_four;
pub mod step06_winner;
pub mod step07_is_full;
pub mod step08_winning_column;
pub mod step09_minimax;

/// The game runs on these: your functions.
pub const RULES: fourinarow::Rules = fourinarow::Rules {
    lowest_empty_row: step01_lowest_empty_row::lowest_empty_row,
    drop_disc: step02_drop_disc::drop_disc,
    next_disc: step03_next_disc::next_disc,
    valid_columns: step04_valid_columns::valid_columns,
    line_of_four: step05_line_of_four::line_of_four,
    winner: step06_winner::winner,
    is_full: step07_is_full::is_full,
    winning_column: step08_winning_column::winning_column,
    minimax: step09_minimax::minimax,
};
