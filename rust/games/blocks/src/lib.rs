//! Falling Blocks: turn and move the falling pieces to fill whole rows before
//! the pile reaches the top.
//!
//! The rules are small functions, the ones learners write in learn/blocks.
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
use model::{Cell, Draw, Piece, Shape, Well};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub move_piece: fn(Piece, i32, i32) -> Piece,
    pub cells_of: fn(Piece) -> Vec<Cell>,
    pub fits: fn(&Well, &[Cell]) -> bool,
    pub lock_piece: fn(Well, Piece) -> Well,
    pub drop_distance: fn(&Well, Piece) -> i32,
    pub rotate: fn(Piece) -> Piece,
    pub wall_kick: fn(&Well, Piece) -> Option<Piece>,
    pub full_rows: fn(&Well) -> Vec<usize>,
    pub clear_rows: fn(Well, &[usize]) -> Well,
    pub score_for: fn(u32, u32) -> u32,
    pub speed_for: fn(u32) -> f64,
    pub next_from_bag: fn(&[Shape], f64) -> Draw,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    move_piece: game::move_piece,
    cells_of: game::cells_of,
    fits: game::fits,
    lock_piece: game::lock_piece,
    drop_distance: game::drop_distance,
    rotate: game::rotate,
    wall_kick: game::wall_kick,
    full_rows: game::full_rows,
    clear_rows: game::clear_rows,
    score_for: game::score_for,
    speed_for: game::speed_for,
    next_from_bag: game::next_from_bag,
};

pub const META: Meta = Meta {
    id: "blocks",
    title: "Falling Blocks",
    blurb: "Turn and move the falling pieces to fill whole rows before the pile reaches the top.",
    order: 120,
    icon,
};

fn icon(painter: &Painter, rect: Rect) {
    pictures::icon(painter, rect);
}

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry {
        meta: META,
        make: Box::new(|| Box::new(App::new(SOLUTION))),
    }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/blocks",
        package: "blocks-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
