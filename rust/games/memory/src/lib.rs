//! Memory: turn over two cards at a time and find all the pairs in as few
//! turns as you can.
//!
//! The rules are small functions, the ones learners write in learn/memory.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod pictures;
pub mod state;
pub mod steps;

use kit::egui::{Color32, Painter, Rect, Shape, Stroke, pos2, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Card, Move};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub can_flip: fn(&[Card], usize) -> bool,
    pub make_pairs: fn(usize) -> Vec<usize>,
    pub is_match: fn(Card, Card) -> bool,
    pub end_turn: fn(Vec<Card>) -> Vec<Card>,
    pub shuffle: fn(&[usize], &mut dyn FnMut() -> f64) -> Vec<usize>,
    pub pairs_found: fn(&[Card]) -> usize,
    pub turns_taken: fn(u32) -> u32,
    pub is_won: fn(&[Card]) -> bool,
    pub best_after: fn(Option<u32>, u32) -> Option<u32>,
    pub move_cursor: fn(usize, Move, usize) -> usize,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    can_flip: game::can_flip,
    make_pairs: game::make_pairs,
    is_match: game::is_match,
    end_turn: game::end_turn,
    shuffle: game::shuffle,
    pairs_found: game::pairs_found,
    turns_taken: game::turns_taken,
    is_won: game::is_won,
    best_after: game::best_after,
    move_cursor: game::move_cursor,
};

pub const META: Meta = Meta {
    id: "memory",
    title: "Memory",
    blurb: "Turn over two cards at a time and find all the pairs in as few turns as you can.",
    order: 30,
    icon,
};

/// Two cards face down, and a pair of hearts that was found.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let scale = rect.width() / 64.0;
    for (x, y, is_up) in [(7.0, 7.0, true), (33.0, 7.0, false), (7.0, 33.0, false), (33.0, 33.0, true)] {
        let card = Rect::from_min_size(rect.min + vec2(x, y) * scale, vec2(24.0, 24.0) * scale);
        if is_up {
            painter.rect_filled(card, 4.0 * scale, app::CARD_WHITE);
            pictures::draw(painter, 6, card.expand(card.width() * 0.05));
        } else {
            painter.rect_filled(card, 4.0 * scale, app::CARD_BACK);
            kit::ui::outline(painter, card.shrink(3.0 * scale), 2.0 * scale, 1.0, Color32::from_rgb(87, 133, 184));
            let (c, r) = (card.center(), 5.0 * scale);
            let diamond = vec![pos2(c.x, c.y - r), pos2(c.x + r, c.y), pos2(c.x, c.y + r), pos2(c.x - r, c.y)];
            painter.add(Shape::convex_polygon(diamond, Color32::from_rgb(98, 142, 192), Stroke::NONE));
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
        folder: "learn/memory",
        package: "memory-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
