//! The 15 Puzzle: slide the numbered tiles back into order, using the one empty space.
//!
//! The rules are small functions, the ones learners write in learn/fifteen.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod game;
pub mod model;
pub mod puzzles;
pub mod state;
pub mod steps;

use kit::egui::{Align2, Painter, Rect, vec2};
use kit::{Entry, Meta, theme, ui};

pub use app::App;
use model::{Cell, Direction, Tiles};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub cell_of: fn(usize, usize) -> Cell,
    pub find_gap: fn(&[u8]) -> usize,
    pub slide: fn(Tiles, usize) -> Tiles,
    pub can_slide: fn(&[u8], usize, usize) -> bool,
    pub format_time: fn(u32) -> String,
    pub is_solved: fn(&[u8]) -> bool,
    pub shuffle: fn(Tiles, usize, usize, &mut dyn FnMut() -> f64) -> Tiles,
    pub tile_for_arrow: fn(&[u8], Direction, usize) -> Option<usize>,
    pub slide_line: fn(Tiles, usize, usize) -> Tiles,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    cell_of: game::cell_of,
    find_gap: game::find_gap,
    slide: game::slide,
    can_slide: game::can_slide,
    format_time: game::format_time,
    is_solved: game::is_solved,
    shuffle: game::shuffle,
    tile_for_arrow: game::tile_for_arrow,
    slide_line: game::slide_line,
};

pub const META: Meta = Meta {
    id: "fifteen",
    title: "15 Puzzle",
    blurb: "Slide the numbered tiles back into order, using the one empty space.",
    order: 40,
    icon,
};

/// The last move of an 8 Puzzle: tile 8 is about to slide into the gap.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let scale = rect.width() / 64.0;
    let rows = [(theme::RED, [1, 2, 3]), (theme::YELLOW, [4, 5, 6]), (theme::BLUE, [7, 0, 8])];
    for (y, (color, tiles)) in rows.iter().enumerate() {
        for (x, tile) in tiles.iter().enumerate() {
            let min = rect.min + vec2((8.0 + x as f32 * 16.0) * scale, (8.0 + y as f32 * 16.0) * scale);
            let tile_rect = Rect::from_min_size(min, vec2(15.0 * scale, 15.0 * scale));
            if *tile == 0 {
                painter.rect_filled(tile_rect, 3.5 * scale, theme::BOARD_LINE);
            } else {
                painter.rect_filled(tile_rect, 3.5 * scale, *color);
                painter.text(tile_rect.center(), Align2::CENTER_CENTER, tile.to_string(), ui::bold(10.0 * scale), theme::TEXT);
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
        folder: "learn/fifteen",
        package: "fifteen-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
