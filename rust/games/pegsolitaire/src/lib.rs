//! Peg Solitaire: jump a peg over another to take it off the board. Leave just one.
//!
//! The rules are small functions, the ones learners write in learn/pegsolitaire.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Cell};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub is_on_board: fn(Cell) -> bool,
    pub peg_at: fn(&Board, Cell) -> bool,
    pub middle_of: fn(Cell, Cell) -> Cell,
    pub can_jump: fn(&Board, Cell, Cell) -> bool,
    pub jump: fn(Board, Cell, Cell) -> Board,
    pub jumps_from: fn(&Board, Cell) -> Vec<Cell>,
    pub pegs_left: fn(&Board) -> usize,
    pub any_jump_left: fn(&Board) -> bool,
    pub rating_for: fn(usize, bool) -> &'static str,
    pub undo: fn(Vec<Board>) -> Vec<Board>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    is_on_board: game::is_on_board,
    peg_at: game::peg_at,
    middle_of: game::middle_of,
    can_jump: game::can_jump,
    jump: game::jump,
    jumps_from: game::jumps_from,
    pegs_left: game::pegs_left,
    any_jump_left: game::any_jump_left,
    rating_for: game::rating_for,
    undo: game::undo,
};

pub const META: Meta = Meta {
    id: "pegsolitaire",
    title: "Peg Solitaire",
    blurb: "Jump a peg over another to take it off the board. Leave just one.",
    order: 45,
    icon,
};

/// The cross-shaped board at the start: a peg in every hole but the center.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let scale = rect.width() / 64.0;
    for (x, y, width, height) in [(4.0, 20.0, 56.0, 24.0), (20.0, 4.0, 24.0, 56.0)] {
        let plate = Rect::from_min_size(rect.min + vec2(x, y) * scale, vec2(width, height) * scale);
        painter.rect_filled(plate, 5.0 * scale, theme::BOARD_LINE);
    }
    for row in 0..7 {
        for col in 0..7 {
            if !drawing::is_hole(col, row) {
                continue;
            }
            let center = rect.min + vec2(8.0 + col as f32 * 8.0, 8.0 + row as f32 * 8.0) * scale;
            if (col, row) == (3, 3) {
                painter.circle_filled(center, 2.25 * scale, app::HOLE);
            } else {
                painter.circle_filled(center, 3.0 * scale, theme::RED);
            }
        }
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
        folder: "learn/pegsolitaire",
        package: "pegsolitaire-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
