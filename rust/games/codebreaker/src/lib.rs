//! Code Breaker: crack the hidden code of four colors. After each guess,
//! markers tell you how close you came.
//!
//! The rules are small functions, the ones learners write in learn/codebreaker.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod pegs;
pub mod saved;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, Stroke, pos2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Answer, Code, Turn};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub add_peg: fn(Code, usize) -> Code,
    pub remove_peg: fn(Code) -> Code,
    pub is_complete: fn(&[usize]) -> bool,
    pub random_code: fn(usize, usize, &mut dyn FnMut() -> f64) -> Code,
    pub exact_matches: fn(&[usize], &[usize]) -> usize,
    pub color_counts: fn(&[usize]) -> Vec<usize>,
    pub answer: fn(&[usize], &[usize]) -> Answer,
    pub is_solved: fn(Answer) -> bool,
    pub all_codes: fn(usize, usize) -> Vec<Code>,
    pub still_possible: fn(&[Code], &[Turn]) -> Vec<Code>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    add_peg: game::add_peg,
    remove_peg: game::remove_peg,
    is_complete: game::is_complete,
    random_code: game::random_code,
    exact_matches: game::exact_matches,
    color_counts: game::color_counts,
    answer: game::answer,
    is_solved: game::is_solved,
    all_codes: game::all_codes,
    still_possible: game::still_possible,
};

pub const META: Meta = Meta {
    id: "codebreaker",
    title: "Code Breaker",
    blurb: "Crack the hidden code of four colors. After each guess, markers tell you how close you came.",
    order: 35,
    icon,
};

/// Three guesses at the code red, purple, white, blue: the last one cracks it.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let rows: [([usize; 4], usize, usize); 3] = [([0, 2, 2, 1], 1, 1), ([3, 0, 5, 2], 2, 1), ([0, 4, 5, 2], 4, 0)];
    let scale = rect.width() / 64.0;
    let at = |x: f32, y: f32| pos2(rect.left() + x * scale, rect.top() + y * scale);
    for (row, (guess, right, wrong)) in rows.iter().enumerate() {
        let y = 15.0 + row as f32 * 17.0;
        for (index, &color) in guess.iter().enumerate() {
            painter.circle_filled(at(8.0 + index as f32 * 11.5, y), 4.8 * scale, pegs::FILLS[color].0);
        }
        for index in 0..4 {
            let center = at(53.5 + (index % 2) as f32 * 6.0, y - 3.0 + (index / 2) as f32 * 6.0);
            if index < *right {
                painter.circle_filled(center, 2.2 * scale, pegs::WHITE);
            } else if index < right + wrong {
                painter.circle_stroke(center, 1.7 * scale, Stroke::new(1.1 * scale, pegs::WHITE));
            } else {
                painter.circle_filled(center, scale, theme::mix(theme::BOARD, theme::WHITE, 0.25));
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
        folder: "learn/codebreaker",
        package: "codebreaker-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
