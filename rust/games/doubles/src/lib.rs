//! Doubles: slide the tiles so that equal numbers meet and double. Can you make 1024?
//!
//! The rules are small functions, the ones learners write in learn/doubles.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod sprites;
pub mod state;
pub mod steps;

use kit::egui::{Align2, Painter, Rect, vec2};
use kit::{Entry, Meta, theme, ui};

pub use app::App;
use model::{Board, Cell, Direction, GameState, MergedRow, Moved, Row};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub empty_cells: fn(&Board) -> Vec<Cell>,
    pub add_random_tile: fn(Board, &mut dyn FnMut() -> f64) -> Board,
    pub slide_row: fn(&[u32]) -> Row,
    pub merge_row: fn(&[u32]) -> MergedRow,
    pub move_left: fn(&Board) -> Moved,
    pub rotate: fn(&Board) -> Board,
    pub move_tiles: fn(&Board, Direction) -> Moved,
    pub can_move: fn(&Board) -> bool,
    pub highest_tile: fn(&Board) -> u32,
    pub undo: fn(GameState) -> GameState,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    empty_cells: game::empty_cells,
    add_random_tile: game::add_random_tile,
    slide_row: game::slide_row,
    merge_row: game::merge_row,
    move_left: game::move_left,
    rotate: game::rotate,
    move_tiles: game::move_tiles,
    can_move: game::can_move,
    highest_tile: game::highest_tile,
    undo: game::undo,
};

pub const META: Meta = Meta {
    id: "doubles",
    title: "Doubles",
    blurb: "Slide the tiles so that equal numbers meet and double. Can you make 1024?",
    order: 90,
    icon,
};

/// Two 2s about to become a 4, next to an 8: the game in one picture.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let scale = rect.width() / 64.0;
    for (value, x, y) in [(2, 0.0, 0.0), (2, 1.0, 0.0), (4, 0.0, 1.0), (8, 1.0, 1.0)] {
        let tile = Rect::from_min_size(rect.min + vec2(8.0 + x * 25.0, 8.0 + y * 25.0) * scale, vec2(23.0, 23.0) * scale);
        painter.rect_filled(tile, 5.0 * scale, app::face_of(value).fill);
        painter.text(tile.center(), Align2::CENTER_CENTER, value.to_string(), ui::bold(14.0 * scale), theme::TEXT);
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
        folder: "learn/doubles",
        package: "doubles-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
