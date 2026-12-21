//! Nonogram: fill in squares so each row and column matches its numbers, and a
//! picture appears.
//!
//! The rules are small functions, the ones learners write in learn/nonogram.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod game;
pub mod grids;
pub mod model;
pub mod pictures;
pub mod solver;
pub mod state;
pub mod steps;

use kit::egui::{Align2, Painter, Rect, pos2, vec2};
use kit::{Entry, Meta, theme, ui};

pub use app::App;
use model::{Cell, Clue, Clues, Grid, Line, Mark};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub cell_at: fn(&Grid, Cell) -> Mark,
    pub next_mark: fn(Mark) -> Mark,
    pub row_of: fn(&Grid, usize) -> Line,
    pub column_of: fn(&Grid, usize) -> Line,
    pub runs_of: fn(&[Mark]) -> Clue,
    pub line_done: fn(&[Mark], &[usize]) -> bool,
    pub is_solved: fn(&Grid, &Clues) -> bool,
    pub paint_line: fn(Cell, Cell) -> Vec<Cell>,
    pub random_picture: fn(usize, &mut dyn FnMut() -> f64) -> Grid,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    cell_at: game::cell_at,
    next_mark: game::next_mark,
    row_of: game::row_of,
    column_of: game::column_of,
    runs_of: game::runs_of,
    line_done: game::line_done,
    is_solved: game::is_solved,
    paint_line: game::paint_line,
    random_picture: game::random_picture,
};

pub const META: Meta = Meta {
    id: "nonogram",
    title: "Nonogram",
    blurb: "Fill in squares so each row and column matches its numbers, and a picture appears.",
    order: 135,
    icon,
};

/// A small puzzle, solved: numbers on top and on the left, filled squares, and
/// crosses on the two squares that stay empty. On the web version's 64 × 64 grid.
fn icon(painter: &Painter, rect: Rect) {
    const PICTURE: [&str; 3] = [".##", "###", "##."];
    const CLUES: [&str; 3] = ["2", "3", "2"];
    const ORIGIN: f32 = 21.0;
    const STEP: f32 = 13.0;
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let k = rect.width() / 64.0;
    let at = |x: f32, y: f32| pos2(rect.left() + x * k, rect.top() + y * k);
    // The web version puts each number's baseline at y; its middle is a little higher.
    for (index, clue) in CLUES.iter().enumerate() {
        let along = ORIGIN + index as f32 * STEP;
        painter.text(at(along + 6.0, ORIGIN - 5.0 - 3.6), Align2::CENTER_CENTER, clue, ui::bold(10.0 * k), theme::WHITE_PIECE);
        painter.text(at(ORIGIN - 7.0, along + 9.5 - 3.6), Align2::CENTER_CENTER, clue, ui::bold(10.0 * k), theme::WHITE_PIECE);
    }
    for (y, line) in PICTURE.iter().enumerate() {
        for (x, symbol) in line.chars().enumerate() {
            let (left, top) = (ORIGIN + x as f32 * STEP, ORIGIN + y as f32 * STEP);
            let square = Rect::from_min_size(at(left, top), vec2(12.0, 12.0) * k);
            if symbol == '#' {
                painter.rect_filled(square, 2.0 * k, theme::GREEN);
            } else {
                painter.rect_filled(square, 2.0 * k, app::EMPTY);
                app::thick_line(painter, at(left + 3.5, top + 3.5), at(left + 8.5, top + 8.5), 1.6 * k, app::CROSS);
                app::thick_line(painter, at(left + 8.5, top + 3.5), at(left + 3.5, top + 8.5), 1.6 * k, app::CROSS);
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
        folder: "learn/nonogram",
        package: "nonogram-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
