//! Your Sea Battle functions, one file per step. Open them in order:
//! src/step01_ship_cells.rs first. The guide beside the game says which
//! one is next, and checks your code every time you save.

// Unfinished steps have unused variables and imports. That's fine.
#![allow(unused)]

pub mod step01_ship_cells;
pub mod step02_fits_on_grid;
pub mod step03_touches_fleet;
pub mod step04_random_fleet;
pub mod step05_has_cell;
pub mod step06_ship_at;
pub mod step07_is_sunk;
pub mod step08_ships_left;
pub mod step09_fleet_sunk;
pub mod step10_computer_shot;
pub mod step11_cells_around;

/// The game runs on these: your functions.
pub const RULES: seabattle::Rules = seabattle::Rules {
    ship_cells: step01_ship_cells::ship_cells,
    fits_on_grid: step02_fits_on_grid::fits_on_grid,
    touches_fleet: step03_touches_fleet::touches_fleet,
    random_fleet: step04_random_fleet::random_fleet,
    has_cell: step05_has_cell::has_cell,
    ship_at: step06_ship_at::ship_at,
    is_sunk: step07_is_sunk::is_sunk,
    ships_left: step08_ships_left::ships_left,
    fleet_sunk: step09_fleet_sunk::fleet_sunk,
    computer_shot: step10_computer_shot::computer_shot,
    cells_around: step11_cells_around::cells_around,
};
