//! Bricks: bounce the ball off your paddle and break every brick in the wall.
//!
//! The rules are small functions, the ones learners write in learn/bricks.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod drawing;
pub mod game;
pub mod model;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Ball, Brick};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub paddle_x: fn(f64, f64) -> f64,
    pub move_ball: fn(Ball, f64) -> Ball,
    pub bounce_off_walls: fn(Ball, f64) -> Ball,
    pub ball_lost: fn(Ball, f64) -> bool,
    pub overlaps: fn(Ball, model::Rect) -> bool,
    pub bounce_off_paddle: fn(Ball, model::Rect) -> Ball,
    pub hit_brick: fn(Ball, &[Brick]) -> Option<usize>,
    pub bounce_off_brick: fn(Ball, model::Rect) -> Ball,
    pub brick_points: fn(u32) -> u32,
    pub build_wall: fn() -> Vec<Brick>,
    pub speed_for: fn(u32) -> f64,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    paddle_x: game::paddle_x,
    move_ball: game::move_ball,
    bounce_off_walls: game::bounce_off_walls,
    ball_lost: game::ball_lost,
    overlaps: game::overlaps,
    bounce_off_paddle: game::bounce_off_paddle,
    hit_brick: game::hit_brick,
    bounce_off_brick: game::bounce_off_brick,
    brick_points: game::brick_points,
    build_wall: game::build_wall,
    speed_for: game::speed_for,
};

pub const META: Meta = Meta {
    id: "bricks",
    title: "Bricks",
    blurb: "Bounce the ball off your paddle and break every brick in the wall.",
    order: 110,
    icon,
};

/// The web version's icon, in a 64 by 64 box: three rows of the wall with two
/// bricks already broken, the ball on its way, and the paddle.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let rows = [[Some(theme::RED); 4], [Some(theme::YELLOW), None, Some(theme::YELLOW), Some(theme::YELLOW)], [
        Some(theme::BLUE),
        Some(theme::BLUE),
        None,
        Some(theme::BLUE),
    ]];
    for (y, row) in rows.iter().enumerate() {
        for (x, color) in row.iter().enumerate() {
            if let Some(color) = color {
                let brick = Rect::from_min_size(at(5.0 + x as f32 * 14.0, 9.0 + y as f32 * 8.5), vec2(12.0, 6.5) * unit);
                painter.rect_filled(brick, 1.6 * unit, *color);
            }
        }
    }
    // The dotted line the ball came along
    let dot = app::CHALK.gamma_multiply(0.6);
    let length = (9.5f32 * 9.5 + 10.5 * 10.5).sqrt();
    for step in 0..4 {
        let along = step as f32 * 4.5 / length;
        painter.circle_filled(at(24.5 + 9.5 * along, 40.5 - 10.5 * along), unit, dot);
    }
    painter.circle_filled(at(21.5, 45.0), 3.6 * unit, app::CHALK);
    painter.rect_filled(Rect::from_min_size(at(10.0, 51.0), vec2(24.0, 5.0) * unit), 2.5 * unit, app::CHALK);
}

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/bricks",
        package: "bricks-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
