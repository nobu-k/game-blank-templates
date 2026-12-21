//! Flood: pick colors to flood the board from the top-left corner. Fill it
//! within the moves.
//!
//! The rules are small functions, the ones learners write in learn/flood.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod look;
pub mod model;
pub mod state;
pub mod steps;

use kit::egui::{Color32, Painter, Rect, Shape, Stroke, pos2, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Cell};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub color_at: fn(&Board, Cell) -> u8,
    pub neighbors_of: fn(Cell, usize) -> Vec<Cell>,
    pub recolor: fn(Board, &[Cell], u8) -> Board,
    pub region: fn(&Board) -> Vec<Cell>,
    pub is_one_color: fn(&Board) -> bool,
    pub moves_left: fn(u32, u32) -> u32,
    pub region_size_after: fn(&Board, u8) -> usize,
    pub best_color: fn(&Board) -> u8,
    pub random_board: fn(usize, u8, &mut dyn FnMut() -> f64) -> Board,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    color_at: game::color_at,
    neighbors_of: game::neighbors_of,
    recolor: game::recolor,
    region: game::region,
    is_one_color: game::is_one_color,
    moves_left: game::moves_left,
    region_size_after: game::region_size_after,
    best_color: game::best_color,
    random_board: game::random_board,
};

pub const META: Meta =
    Meta { id: "flood", title: "Flood", blurb: "Pick colors to flood the board from the top-left corner. Fill it within the moves.", order: 55, icon };

/// A small board: the blue region from the top-left corner has its outline.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    const COLORS: [[u8; 4]; 4] = [[2, 2, 2, 1], [3, 0, 2, 1], [2, 2, 2, 3], [1, 4, 3, 0]];
    const REGION: [(usize, usize); 7] = [(0, 0), (1, 0), (2, 0), (2, 1), (0, 2), (1, 2), (2, 2)];
    // M8 8H44V44H8V32H32V20H8Z, in the icon's 64 units.
    const OUTLINE: [(f32, f32); 8] = [(8.0, 8.0), (44.0, 8.0), (44.0, 44.0), (8.0, 44.0), (8.0, 32.0), (32.0, 32.0), (32.0, 20.0), (8.0, 20.0)];
    let scale = rect.width() / 64.0;
    for (y, row) in COLORS.iter().enumerate() {
        for (x, &color) in row.iter().enumerate() {
            let inset = if REGION.contains(&(x, y)) { 0.0 } else { 1.0 };
            let min = rect.min + vec2((8.0 + x as f32 * 12.0 + inset) * scale, (8.0 + y as f32 * 12.0 + inset) * scale);
            let square = Rect::from_min_size(min, vec2((12.0 - 2.0 * inset) * scale, (12.0 - 2.0 * inset) * scale));
            painter.rect_filled(square, if inset == 0.0 { 0.0 } else { 2.5 * scale }, look::fill_of(color).0);
        }
    }
    let points: Vec<_> = OUTLINE.iter().map(|&(x, y)| pos2(rect.left() + x * scale, rect.top() + y * scale)).collect();
    painter.add(Shape::closed_line(points.clone(), Stroke::new(4.0 * scale, Color32::from_rgba_unmultiplied(13, 22, 29, 191))));
    painter.add(Shape::closed_line(points, Stroke::new(1.75 * scale, Color32::WHITE)));
}

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup { meta: META, folder: "learn/flood", package: "flood-learn", steps: steps::steps(), rules, make: |rules| Box::new(App::new(rules)) }
}
