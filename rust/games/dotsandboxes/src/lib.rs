//! Dots and Boxes: take turns joining dots, and close a box to claim it.
//!
//! The rules are small functions, the ones learners write in learn/dotsandboxes.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod describe;
pub mod drawing;
pub mod game;
pub mod geometry;
pub mod model;
pub mod saved;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, pos2, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Dir, GameState, Line, Owners, Point, Scores};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub nearest_line: fn(Point) -> Line,
    pub all_lines: fn(i32) -> Vec<Line>,
    pub is_drawn: fn(&[Line], Line) -> bool,
    pub sides_drawn: fn(&[Line], model::Box) -> usize,
    pub boxes_of: fn(Line, i32) -> Vec<model::Box>,
    pub completed_by: fn(&[Line], Line, i32) -> Vec<model::Box>,
    pub draw_line: fn(GameState, Line) -> GameState,
    pub scores: fn(&Owners) -> Scores,
    pub is_over: fn(&GameState) -> bool,
    pub safe_lines: fn(&[Line], i32) -> Vec<Line>,
    pub choose_line: fn(&GameState, f64) -> Option<Line>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    nearest_line: game::nearest_line,
    all_lines: game::all_lines,
    is_drawn: game::is_drawn,
    sides_drawn: game::sides_drawn,
    boxes_of: game::boxes_of,
    completed_by: game::completed_by,
    draw_line: game::draw_line,
    scores: game::scores,
    is_over: game::is_over,
    safe_lines: game::safe_lines,
    choose_line: game::choose_line,
};

pub const META: Meta = Meta {
    id: "dotsandboxes",
    title: "Dots and Boxes",
    blurb: "Take turns joining dots. Close a box to claim it and draw again: most boxes wins.",
    order: 65,
    icon,
};

/// Two boxes claimed, one by each player, and the last line of a third box
/// about to be drawn.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let dot = |n: i32| 10.0 + n as f32 * 22.0;
    painter.rect_filled(Rect::from_min_size(at(13.0, 13.0), vec2(16.0, 16.0) * unit), 2.5 * unit, theme::BLUE);
    painter.circle_filled(at(21.0, 21.0), 4.2 * unit, theme::BLUE_INK);
    painter.rect_filled(Rect::from_min_size(at(35.0, 13.0), vec2(16.0, 16.0) * unit), 2.5 * unit, theme::RED);
    painter.add(kit::egui::Shape::convex_polygon(vec![at(43.0, 16.5), at(47.5, 25.0), at(38.5, 25.0)], theme::RED_INK, kit::egui::Stroke::NONE));
    let width = 2.6 * unit;
    let across = [(0, 0), (1, 0), (0, 1), (1, 1), (0, 2)].map(|(col, row)| Line { dir: Dir::Across, col, row });
    let down = [(0, 0), (1, 0), (2, 0), (0, 1), (2, 1)].map(|(col, row)| Line { dir: Dir::Down, col, row });
    for line in across.into_iter().chain(down) {
        let (from, to) = geometry::ends_of(line);
        let (from, to) = (at(dot(from.x as i32), dot(from.y as i32)), at(dot(to.x as i32), dot(to.y as i32)));
        app::capsule(painter, from, to, width, app::DOT);
    }
    app::capsule(painter, at(dot(1), dot(1)), at(dot(1), dot(2)), width, theme::mix(theme::BOARD, theme::BLUE, 0.6));
    for row in 0..3 {
        for col in 0..3 {
            painter.circle_filled(pos2(rect.min.x + dot(col) * unit, rect.min.y + dot(row) * unit), 3.0 * unit, app::DOT);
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
        folder: "learn/dotsandboxes",
        package: "dotsandboxes-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
