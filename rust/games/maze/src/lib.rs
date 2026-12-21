//! Maze: find the way from the top left to the flag. Every round has a new maze.
//!
//! The rules are small functions, the ones learners write in learn/maze.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod mazes;
pub mod model;
pub mod pictures;
pub mod state;
pub mod steps;

use kit::{Entry, Meta};

pub use app::App;
use model::{Cell, Direction, Maze, Visited};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub neighbor: fn(Cell, Direction) -> Cell,
    pub direction_to: fn(Cell, Cell) -> Option<Direction>,
    pub is_inside: fn(Cell, usize) -> bool,
    pub can_step: fn(&Maze, Cell, Direction) -> bool,
    pub is_at_exit: fn(Cell, usize) -> bool,
    pub unvisited_neighbors: fn(Cell, &Visited, usize) -> Vec<Cell>,
    pub remove_wall: fn(Maze, Cell, Cell) -> Maze,
    pub carve_maze: fn(usize, &mut dyn FnMut() -> f64) -> Maze,
    pub shortest_way: fn(&Maze, Cell, Cell) -> Vec<Cell>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    neighbor: game::neighbor,
    direction_to: game::direction_to,
    is_inside: game::is_inside,
    can_step: game::can_step,
    is_at_exit: game::is_at_exit,
    unvisited_neighbors: game::unvisited_neighbors,
    remove_wall: game::remove_wall,
    carve_maze: game::carve_maze,
    shortest_way: game::shortest_way,
};

pub const META: Meta = Meta {
    id: "maze",
    title: "Maze",
    blurb: "Find the way from the top left to the flag. Every round has a new maze.",
    order: 58,
    icon: pictures::icon,
};

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/maze",
        package: "maze-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
