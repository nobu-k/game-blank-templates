//! Tic-Tac-Toe: get three in a row before the computer or a friend does.
//!
//! The rules are small functions, the ones learners write in learn/tictactoe.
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

use kit::egui::{Painter, Rect, pos2, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Line, Mark};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub place_mark: fn(Board, usize, Mark) -> Board,
    pub next_mark: fn(&Board) -> Mark,
    pub empty_squares: fn(&Board) -> Vec<usize>,
    pub three_in_a_row: fn(&Board, Line) -> bool,
    pub winner: fn(&Board) -> Option<Mark>,
    pub is_full: fn(&Board) -> bool,
    pub winning_move: fn(&Board, Mark) -> Option<usize>,
    pub minimax: fn(&Board, Mark) -> i32,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    place_mark: game::place_mark,
    next_mark: game::next_mark,
    empty_squares: game::empty_squares,
    three_in_a_row: game::three_in_a_row,
    winner: game::winner,
    is_full: game::is_full,
    winning_move: game::winning_move,
    minimax: game::minimax,
};

pub const META: Meta = Meta {
    id: "tictactoe",
    title: "Tic-Tac-Toe",
    blurb: "Get three in a row before the computer or a friend does.",
    order: 20,
    icon,
};

/// X has three in a row diagonally, and those squares light up as in the game.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let marks = [Some(Mark::X), Some(Mark::O), None, None, Some(Mark::X), None, Some(Mark::O), None, Some(Mark::X)];
    let unit = rect.width() / 64.0;
    for (square, mark) in marks.into_iter().enumerate() {
        let min = rect.min + vec2(8.0 + (square % 3) as f32 * 16.0, 8.0 + (square / 3) as f32 * 16.0) * unit;
        let tile = Rect::from_min_size(min, vec2(15.0, 15.0) * unit);
        let lit = [0, 4, 8].contains(&square);
        painter.rect_filled(tile, 3.5 * unit, if lit { theme::RED } else { theme::BOARD_LINE });
        let width = 2.25 * unit;
        match mark {
            Some(Mark::X) => {
                let color = if lit { theme::RED_INK } else { theme::RED };
                let (a, b) = (4.5 * unit, 10.5 * unit);
                app::stroke_line(painter, pos2(min.x + a, min.y + a), pos2(min.x + b, min.y + b), width, color);
                app::stroke_line(painter, pos2(min.x + b, min.y + a), pos2(min.x + a, min.y + b), width, color);
            }
            Some(Mark::O) => {
                let color = if lit { theme::BLUE_INK } else { theme::BLUE };
                app::stroke_ring(painter, tile.center(), 3.6 * unit, width, color, 1.0);
            }
            None => {}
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
        folder: "learn/tictactoe",
        package: "tictactoe-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
