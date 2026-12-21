//! Minesweeper: find the hidden mines. Each number tells how many touch its square.
//!
//! The rules are small functions, the ones learners write in learn/minesweeper.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod state;
pub mod steps;

use kit::egui::{Align2, Color32, Painter, Rect, pos2, vec2};
use kit::{Entry, Meta, theme, ui};

pub use app::App;
use model::{Board, Cell};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub reveal: fn(Board, Cell) -> Board,
    pub neighbors_of: fn(Cell, usize) -> Vec<Cell>,
    pub place_mines: fn(usize, usize, Cell, &mut dyn FnMut() -> f64) -> Vec<Cell>,
    pub count_mines_around: fn(&Board, Cell) -> usize,
    pub reveal_area: fn(Board, Cell) -> Board,
    pub toggle_flag: fn(Board, Cell) -> Board,
    pub mines_left: fn(&Board, usize) -> i32,
    pub is_won: fn(&Board) -> bool,
    pub reveal_mines: fn(Board) -> Board,
    pub chord: fn(Board, Cell) -> Board,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    reveal: game::reveal,
    neighbors_of: game::neighbors_of,
    place_mines: game::place_mines,
    count_mines_around: game::count_mines_around,
    reveal_area: game::reveal_area,
    toggle_flag: game::toggle_flag,
    mines_left: game::mines_left,
    is_won: game::is_won,
    reveal_mines: game::reveal_mines,
    chord: game::chord,
};

pub const META: Meta = Meta {
    id: "minesweeper",
    title: "Minesweeper",
    blurb: "Find the hidden mines. Each number tells how many touch its square.",
    order: 70,
    icon,
};

/// A corner of a game: covered squares, numbers and a flag on a mine.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let squares = [["", "", ""], ["flag", "2", ""], ["1", "1", ""]];
    let k = rect.width() / 64.0;
    for (y, line) in squares.iter().enumerate() {
        for (x, content) in line.iter().enumerate() {
            let min = rect.min + vec2(8.0 + x as f32 * 16.0, 8.0 + y as f32 * 16.0) * k;
            let square = Rect::from_min_size(min, vec2(15.0, 15.0) * k);
            let at = |dx: f32, dy: f32| pos2(min.x + dx * k, min.y + dy * k);
            match *content {
                "" => {
                    painter.rect_filled(square, 3.0 * k, app::COVERED);
                }
                "flag" => {
                    painter.rect_filled(square, 3.0 * k, app::COVERED);
                    painter.rect_filled(Rect::from_min_max(at(5.6, 2.5), at(7.4, 11.5)), 0.0, app::FLAG_WHITE);
                    painter.rect_filled(Rect::from_min_max(at(3.0, 11.0), at(10.4, 13.0)), 0.0, app::FLAG_WHITE);
                    painter.add(kit::egui::Shape::convex_polygon(vec![at(7.4, 2.5), at(12.8, 5.5), at(7.4, 8.5)], theme::RED, kit::egui::Stroke::NONE));
                }
                number => {
                    painter.rect_filled(square, 3.0 * k, app::REVEALED);
                    let color = if number == "1" { Color32::from_rgb(31, 95, 209) } else { Color32::from_rgb(29, 125, 58) };
                    painter.text(square.center(), Align2::CENTER_CENTER, number, ui::bold(11.5 * k), color);
                }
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
        folder: "learn/minesweeper",
        package: "minesweeper-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
