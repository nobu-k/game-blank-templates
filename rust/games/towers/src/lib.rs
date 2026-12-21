//! Towers: move the tower to the right peg, one disc at a time, never a disc on a smaller one.
//!
//! The rules are small functions, the ones learners write in learn/towers.
//! Everything else calls them through a `Rules` table, so the same game runs
//! on the finished functions in game.rs or on a learner's.

pub mod app;
pub mod describe;
pub mod drawing;
pub mod game;
pub mod model;
pub mod state;
pub mod steps;

use kit::egui::{Color32, Painter, Rect, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Move, Pegs};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub start_pegs: fn(u32) -> Pegs,
    pub top_disc: fn(&[u32]) -> u32,
    pub move_disc: fn(Pegs, usize, usize) -> Pegs,
    pub can_move: fn(&Pegs, usize, usize) -> bool,
    pub is_solved: fn(&Pegs, u32) -> bool,
    pub fewest_moves: fn(u32) -> u32,
    pub spare_of: fn(usize, usize) -> usize,
    pub solve: fn(u32, usize, usize) -> Vec<Move>,
    pub rating: fn(u32, u32) -> &'static str,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    start_pegs: game::start_pegs,
    top_disc: game::top_disc,
    move_disc: game::move_disc,
    can_move: game::can_move,
    is_solved: game::is_solved,
    fewest_moves: game::fewest_moves,
    spare_of: game::spare_of,
    solve: game::solve,
    rating: game::rating,
};

pub const META: Meta = Meta {
    id: "towers",
    title: "Towers",
    blurb: "Move the tower to the right peg, one disc at a time, never a disc on a smaller one.",
    order: 38,
    icon,
};

/// Partway through: two discs on the left peg, one in the middle, and the
/// smallest on its way to the right peg. (peg, level, width, color)
const ICON_DISCS: [(f32, f32, f32, Color32); 4] =
    [(0.0, 0.0, 19.0, theme::GREEN), (0.0, 1.0, 15.0, theme::BLUE), (1.0, 0.0, 11.5, theme::YELLOW), (2.0, 4.0, 8.5, theme::RED)];

/// The web version's 64 by 64 picture, scaled to rect.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let scale = rect.width() / 64.0;
    let paint = |x: f32, y: f32, width: f32, height: f32, color: Color32| {
        let shape = Rect::from_min_size(rect.min + vec2(x, y) * scale, vec2(width, height) * scale);
        painter.rect_filled(shape, shape.height().min(shape.width()) / 2.0, color);
    };
    let base = Rect::from_min_size(rect.min + vec2(3.0, 50.0) * scale, vec2(58.0, 6.0) * scale);
    painter.rect_filled(base, 2.0 * scale, app::BASE_TOP);
    for peg in 0..3 {
        paint(13.0 + peg as f32 * 19.0 - 1.5, 24.0, 3.0, 26.0, app::POLE_MIDDLE);
    }
    for (peg, level, width, color) in ICON_DISCS {
        paint(13.0 + peg * 19.0 - width / 2.0, 43.5 - level * 7.0, width, 6.5, color);
    }
}

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/towers",
        package: "towers-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
