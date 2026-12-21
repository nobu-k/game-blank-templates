//! Lights Out: pressing a light switches it and its neighbors. Switch them all off.
//!
//! The rules are small functions, the ones learners write in learn/lightsout.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, Stroke, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Board, Cell};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub is_lit: fn(&Board, Cell) -> bool,
    pub flip: fn(Board, Cell) -> Board,
    pub neighbors_of: fn(Cell) -> Vec<Cell>,
    pub press: fn(Board, Cell) -> Board,
    pub count_lit: fn(&Board) -> usize,
    pub is_solved: fn(&Board) -> bool,
    pub random_puzzle: fn(usize, usize, &mut dyn FnMut() -> f64) -> Board,
    pub chase_hint: fn(&Board) -> Vec<Cell>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    is_lit: game::is_lit,
    flip: game::flip,
    neighbors_of: game::neighbors_of,
    press: game::press,
    count_lit: game::count_lit,
    is_solved: game::is_solved,
    random_puzzle: game::random_puzzle,
    chase_hint: game::chase_hint,
};

pub const META: Meta = Meta {
    id: "lightsout",
    title: "Lights Out",
    blurb: "Pressing a light switches it and its neighbors. Switch them all off.",
    order: 10,
    icon,
};

/// A plus of lights that are on, as one press leaves it on a dark board.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let lit = [[false, true, false], [true, true, true], [false, true, false]];
    let scale = rect.width() / 64.0;
    for (y, line) in lit.iter().enumerate() {
        for (x, &on) in line.iter().enumerate() {
            let min = rect.min + vec2(8.0 + x as f32 * 16.0, 8.0 + y as f32 * 16.0) * scale;
            let light = Rect::from_min_size(min, vec2(15.0, 15.0) * scale);
            painter.rect_filled(light, 3.5 * scale, if on { theme::YELLOW } else { theme::BOARD_LINE });
            let center = light.center();
            if on {
                painter.circle_filled(center, 3.25 * scale, app::BULB_ON);
            } else {
                painter.circle_stroke(center, 3.25 * scale, Stroke::new(1.5 * scale, app::BULB_OFF));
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
        folder: "learn/lightsout",
        package: "lightsout-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
