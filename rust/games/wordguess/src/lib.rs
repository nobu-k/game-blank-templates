//! Word Guess: find the hidden word one letter at a time, before all the
//! balloons pop.
//!
//! The rules are small functions, the ones learners write in learn/wordguess.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod balloons;
pub mod game;
pub mod model;
pub mod saved;
pub mod state;
pub mod steps;
pub mod words;

use kit::egui::{Align2, Color32, Painter, Rect, Shape, Stroke, pos2, vec2};
use kit::{Entry, Meta, theme, ui};

pub use app::App;
use model::{Entry as WordEntry, LetterState, Streak};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub masked_word: fn(&str, &[char]) -> String,
    pub letter_for_key: fn(&str) -> Option<char>,
    pub is_miss: fn(&str, char) -> bool,
    pub misses_left: fn(&str, &[char], i32) -> i32,
    pub add_guess: fn(Vec<char>, char) -> Vec<char>,
    pub letter_state: fn(&str, &[char], char) -> LetterState,
    pub is_won: fn(&str, &[char]) -> bool,
    pub pick_word: fn(&[WordEntry], f64) -> WordEntry,
    pub streak_after: fn(Streak, bool) -> Streak,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    masked_word: game::masked_word,
    letter_for_key: game::letter_for_key,
    is_miss: game::is_miss,
    misses_left: game::misses_left,
    add_guess: game::add_guess,
    letter_state: game::letter_state,
    is_won: game::is_won,
    pick_word: game::pick_word,
    streak_after: game::streak_after,
};

pub const META: Meta = Meta {
    id: "wordguess",
    title: "Word Guess",
    blurb: "Find the hidden word one letter at a time, before all the balloons pop.",
    order: 25,
    icon,
};

/// Three balloons over a word with one letter still to find, in a square 64 units across.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    let at = |x: f32, y: f32| pos2(rect.left() + x * unit, rect.top() + y * unit);
    let balloons = [(19.0, 15.0, theme::RED), (45.0, 15.0, theme::BLUE), (32.0, 11.0, theme::YELLOW)];
    for (x, y, _) in balloons {
        let points = balloons::quadratic(pos2(x, y + 10.0), pos2(x + (32.0 - x) * 0.25, y + 18.0), pos2(32.0, 35.0));
        let points = points.into_iter().map(|point| at(point.x, point.y)).collect();
        painter.add(Shape::line(points, Stroke::new(unit, Color32::from_white_alpha(153))));
    }
    for (x, y, color) in balloons {
        let outline = (0..32)
            .map(|index| {
                let angle = index as f32 / 32.0 * std::f32::consts::TAU;
                at(x + 8.5 * angle.cos(), y + 10.0 * angle.sin())
            })
            .collect();
        painter.add(Shape::convex_polygon(outline, color, Stroke::NONE));
    }
    for (index, letter) in ["C", "", "T"].into_iter().enumerate() {
        let x = 8.0 + index as f32 * 17.0;
        let fill = Color32::from_white_alpha(if letter.is_empty() { 15 } else { 41 });
        painter.rect_filled(Rect::from_min_size(at(x, 39.0), vec2(14.0, 18.0) * unit), 2.5 * unit, fill);
        painter.rect_filled(Rect::from_min_size(at(x, 55.0), vec2(14.0, 2.0) * unit), 0.0, theme::WHITE);
        if !letter.is_empty() {
            painter.text(at(x + 7.0, 48.0), Align2::CENTER_CENTER, letter, ui::bold(13.0 * unit), theme::WHITE);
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
        folder: "learn/wordguess",
        package: "wordguess-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
