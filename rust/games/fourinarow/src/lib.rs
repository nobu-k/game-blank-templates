//! Four in a Row: drop discs into the grid and line up four before the
//! computer or a friend does.
//!
//! The rules are small functions, the ones learners write in learn/fourinarow.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod describe;
pub mod drawing;
pub mod game;
pub mod model;
pub mod saved;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, Stroke, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Cell, Direction, Disc, Win};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub lowest_empty_row: fn(&Board, usize) -> Option<usize>,
    pub drop_disc: fn(Board, usize, Disc) -> Board,
    pub next_disc: fn(&Board) -> Disc,
    pub valid_columns: fn(&Board) -> Vec<usize>,
    pub line_of_four: fn(&Board, Cell, Direction) -> Vec<Cell>,
    pub winner: fn(&Board) -> Option<Win>,
    pub is_full: fn(&Board) -> bool,
    pub winning_column: fn(&Board, Disc) -> Option<usize>,
    pub minimax: fn(&Board, Disc, u32) -> i32,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    lowest_empty_row: game::lowest_empty_row,
    drop_disc: game::drop_disc,
    next_disc: game::next_disc,
    valid_columns: game::valid_columns,
    line_of_four: game::line_of_four,
    winner: game::winner,
    is_full: game::is_full,
    winning_column: game::winning_column,
    minimax: game::minimax,
};

pub const META: Meta = Meta {
    id: "fourinarow",
    title: "Four in a Row",
    blurb: "Drop discs into the grid and line up four before the computer or a friend does.",
    order: 60,
    icon,
};

/// Red has four in a row diagonally, and those spaces light up as in the game.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let drawing = [". . . . . . .", ". . . . . . .", ". . . . R . .", ". . . R Y . .", ". . R Y Y . Y", ". R Y R Y R ."];
    let lit = [(1, 5), (2, 4), (3, 3), (4, 2)];
    let unit = rect.width() / 64.0;
    for (row, line) in drawing.iter().enumerate() {
        for (col, char) in line.split(' ').enumerate() {
            let min = rect.min + vec2(4.5 + col as f32 * 8.0, 8.5 + row as f32 * 8.0) * unit;
            let space = Rect::from_min_size(min, vec2(7.0, 7.0) * unit);
            let is_lit = lit.contains(&(col, row));
            painter.rect_filled(space, 1.6 * unit, if is_lit { theme::mix(theme::BOARD_LINE, theme::RED, 0.45) } else { theme::BOARD_LINE });
            match char {
                "R" => {
                    painter.circle_filled(space.center(), 2.9 * unit, theme::RED);
                    if is_lit {
                        painter.circle_stroke(space.center(), 2.9 * unit, Stroke::new(0.7 * unit, theme::WHITE));
                    }
                }
                "Y" => {
                    let tile = Rect::from_min_size(min + vec2(0.85, 0.85) * unit, vec2(5.3, 5.3) * unit);
                    painter.rect_filled(tile, 1.2 * unit, theme::YELLOW);
                }
                _ => {}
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
        folder: "learn/fourinarow",
        package: "fourinarow-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
