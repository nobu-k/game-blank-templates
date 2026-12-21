//! Mancala: sow stones around the board, one pit at a time. Land in your
//! store to go again, and fill it the most.
//!
//! The rules are small functions, the ones learners write in learn/mancala.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod describe;
pub mod drawing;
pub mod game;
pub mod layout;
pub mod model;
pub mod saved;
pub mod state;
pub mod steps;

use kit::egui::{Color32, Painter, Rect, Stroke, StrokeKind, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Player, Sowing};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub pits_of: fn(Player) -> Vec<usize>,
    pub store_of: fn(Player) -> usize,
    pub next_pit: fn(usize, Player) -> usize,
    pub sow: fn(Board, usize, Player) -> Sowing,
    pub is_extra_turn: fn(usize, Player) -> bool,
    pub opposite_pit: fn(usize) -> usize,
    pub capture: fn(Board, usize, Player) -> Board,
    pub is_over: fn(&Board) -> bool,
    pub sweep: fn(Board) -> Board,
    pub winner: fn(&Board) -> Option<Player>,
    pub choose_move: fn(&Board, Player, f64) -> Option<usize>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    pits_of: game::pits_of,
    store_of: game::store_of,
    next_pit: game::next_pit,
    sow: game::sow,
    is_extra_turn: game::is_extra_turn,
    opposite_pit: game::opposite_pit,
    capture: game::capture,
    is_over: game::is_over,
    sweep: game::sweep,
    winner: game::winner,
    choose_move: game::choose_move,
};

pub const META: Meta = Meta {
    id: "mancala",
    title: "Mancala",
    blurb: "Sow stones around the board, one pit at a time. Land in your store to go again, and fill it the most.",
    order: 75,
    icon,
};

/// A small board: a store at each end, two rows of three pits, and stones.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let hole = Color32::from_black_alpha(89);
    painter.rect_filled(Rect::from_min_size(at(5.0, 15.0), vec2(54.0, 34.0) * unit), 9.0 * unit, theme::BOARD_LINE);
    for (x, color) in [(8.0, theme::PURPLE), (48.0, theme::GREEN)] {
        let store = Rect::from_min_size(at(x, 18.0), vec2(8.0, 28.0) * unit);
        painter.rect(store, 4.0 * unit, hole, Stroke::new(1.5 * unit, color), StrokeKind::Middle);
    }
    for stone in 0..5 {
        let dx = if stone % 2 == 1 { 1.3 } else { -1.3 };
        painter.circle_filled(at(52.0 + dx, 38.0 - stone as f32 * 3.0), 1.7 * unit, app::PALE);
    }
    for y in [34.0, 30.0] {
        painter.circle_filled(at(12.0, y), 1.7 * unit, app::PALE);
    }
    let spots = [(-1.6, -1.2), (1.7, 0.4), (-0.9, 2.0), (0.6, -2.4)];
    for (x, y, stones) in [(23.0, 23.0, 2), (32.0, 23.0, 0), (41.0, 23.0, 3), (23.0, 41.0, 1), (32.0, 41.0, 4), (41.0, 41.0, 2)] {
        painter.circle_filled(at(x, y), 4.6 * unit, hole);
        for &(dx, dy) in &spots[..stones] {
            painter.circle_filled(at(x + dx, y + dy), 1.5 * unit, app::PALE);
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
        folder: "learn/mancala",
        package: "mancala-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
