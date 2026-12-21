//! SameGame: remove groups of matching tiles. The bigger the group, the more points.
//!
//! The rules are small functions, the ones learners write in learn/samegame.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, pos2, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Cell, Column, GameState, Tile};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub random_color: fn(u8, f64) -> u8,
    pub tile_at: fn(&Board, Cell) -> Option<Tile>,
    pub remove_from_column: fn(&[Tile], &[Tile]) -> Column,
    pub neighbors_of: fn(Cell) -> Vec<Cell>,
    pub matching_neighbors: fn(&Board, Cell) -> Vec<Cell>,
    pub group_at: fn(&Board, Cell) -> Vec<Tile>,
    pub is_removable: fn(&[Tile]) -> bool,
    pub close_gaps: fn(Board) -> Board,
    pub count_tiles: fn(&Board) -> usize,
    pub group_score: fn(usize) -> u32,
    pub has_moves: fn(&Board) -> bool,
    pub clamp_cell: fn(&Board, Cell) -> Cell,
    pub undo: fn(GameState) -> GameState,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    random_color: game::random_color,
    tile_at: game::tile_at,
    remove_from_column: game::remove_from_column,
    neighbors_of: game::neighbors_of,
    matching_neighbors: game::matching_neighbors,
    group_at: game::group_at,
    is_removable: game::is_removable,
    close_gaps: game::close_gaps,
    count_tiles: game::count_tiles,
    group_score: game::group_score,
    has_moves: game::has_moves,
    clamp_cell: game::clamp_cell,
    undo: game::undo,
};

pub const META: Meta = Meta {
    id: "samegame",
    title: "SameGame",
    blurb: "Remove groups of matching tiles. The bigger the group, the more points.",
    order: 80,
    icon,
};

fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let colors = [[0, 0, 1], [2, 0, 1], [2, 3, 3]];
    let size = rect.width() * 0.25;
    let gap = rect.width() * 0.0;
    let start = rect.center() - vec2(size * 1.5 + gap, size * 1.5 + gap);
    for (row, line) in colors.iter().enumerate() {
        for (col, color) in line.iter().enumerate() {
            let min = pos2(start.x + col as f32 * (size + gap), start.y + row as f32 * (size + gap));
            let tile = Rect::from_min_size(min, vec2(size, size)).shrink(2.0);
            painter.rect_filled(tile, 4.0, theme::PIECES[*color].0);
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
        folder: "learn/samegame",
        package: "samegame-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
