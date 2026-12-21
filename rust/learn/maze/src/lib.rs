//! Your Maze functions, one file per step. Open them in order:
//! src/step01_neighbor.rs first. The guide beside the game says which one is
//! next, and checks your code every time you save.

// Unfinished steps have unused variables and imports, and starters are
// deliberately too simple. That's fine.
#![allow(unused)]

pub mod step01_neighbor;
pub mod step02_direction_to;
pub mod step03_is_inside;
pub mod step04_can_step;
pub mod step05_is_at_exit;
pub mod step06_unvisited_neighbors;
pub mod step07_remove_wall;
pub mod step08_carve_maze;
pub mod step09_shortest_way;

/// The game runs on these: your functions.
pub const RULES: maze::Rules = maze::Rules {
    neighbor: step01_neighbor::neighbor,
    direction_to: step02_direction_to::direction_to,
    is_inside: step03_is_inside::is_inside,
    can_step: step04_can_step::can_step,
    is_at_exit: step05_is_at_exit::is_at_exit,
    unvisited_neighbors: step06_unvisited_neighbors::unvisited_neighbors,
    remove_wall: step07_remove_wall::remove_wall,
    carve_maze: step08_carve_maze::carve_maze,
    shortest_way: step09_shortest_way::shortest_way,
};
