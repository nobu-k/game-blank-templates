//! Your Minesweeper functions, one file per step. Open them in order:
//! src/step01_reveal.rs first. The guide beside the game says which one is
//! next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_reveal;
pub mod step02_neighbors_of;
pub mod step03_place_mines;
pub mod step04_count_mines_around;
pub mod step05_reveal_area;
pub mod step06_toggle_flag;
pub mod step07_mines_left;
pub mod step08_is_won;
pub mod step09_reveal_mines;
pub mod step10_chord;

/// The game runs on these: your functions.
pub const RULES: minesweeper::Rules = minesweeper::Rules {
    reveal: step01_reveal::reveal,
    neighbors_of: step02_neighbors_of::neighbors_of,
    place_mines: step03_place_mines::place_mines,
    count_mines_around: step04_count_mines_around::count_mines_around,
    reveal_area: step05_reveal_area::reveal_area,
    toggle_flag: step06_toggle_flag::toggle_flag,
    mines_left: step07_mines_left::mines_left,
    is_won: step08_is_won::is_won,
    reveal_mines: step09_reveal_mines::reveal_mines,
    chord: step10_chord::chord,
};
