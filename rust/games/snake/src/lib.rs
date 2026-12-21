//! Snake: steer the snake to the apples. Each one makes it longer, and faster.
//!
//! The rules are small functions, the ones learners write in learn/snake.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod pictures;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect};
use kit::{Entry, Meta};

pub use app::App;
use model::{Cell, Direction};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub next_cell: fn(Cell, Direction) -> Cell,
    pub move_snake: fn(&[Cell], Direction) -> Vec<Cell>,
    pub turn: fn(Direction, Direction) -> Direction,
    pub hits_wall: fn(Cell) -> bool,
    pub same_cell: fn(Cell, Cell) -> bool,
    pub random_free_cell: fn(&[Cell], f64) -> Option<Cell>,
    pub move_or_grow: fn(&[Cell], Direction, Cell) -> Vec<Cell>,
    pub hits_itself: fn(&[Cell]) -> bool,
    pub speed_for: fn(usize) -> f64,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    next_cell: game::next_cell,
    move_snake: game::move_snake,
    turn: game::turn,
    hits_wall: game::hits_wall,
    same_cell: game::same_cell,
    random_free_cell: game::random_free_cell,
    move_or_grow: game::move_or_grow,
    hits_itself: game::hits_itself,
    speed_for: game::speed_for,
};

pub const META: Meta = Meta {
    id: "snake",
    title: "Snake",
    blurb: "Steer the snake to the apples. Each one makes it longer, and faster.",
    order: 50,
    icon,
};

fn icon(painter: &Painter, rect: Rect) {
    pictures::icon(painter, rect);
}

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/snake",
        package: "snake-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
