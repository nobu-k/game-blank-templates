//! Sea Battle: hide your fleet and take turns firing at the computer's. Sink
//! all its ships before it sinks yours.
//!
//! The rules are small functions, the ones learners write in learn/seabattle.
//! Everything else calls them through a `Rules` table, so the same game runs on
//! the finished functions in game.rs or on a learner's.

pub mod app;
pub mod describe;
pub mod drawing;
pub mod game;
pub mod model;
pub mod saved;
pub mod shapes;
pub mod state;
pub mod steps;

use kit::egui::{Painter, Rect, Stroke, pos2, vec2};
use kit::{Entry, Meta, theme};

pub use app::App;
use model::{Cell, Ship};

/// One entry for each function a learner writes, in step order.
#[derive(Clone, Copy)]
pub struct Rules {
    pub ship_cells: fn(Ship) -> Vec<Cell>,
    pub fits_on_grid: fn(&[Cell]) -> bool,
    pub touches_fleet: fn(&[Cell], &[Ship]) -> bool,
    pub random_fleet: fn(&mut dyn FnMut() -> f64) -> Vec<Ship>,
    pub has_cell: fn(&[Cell], Cell) -> bool,
    pub ship_at: fn(&[Ship], Cell) -> Option<Ship>,
    pub is_sunk: fn(Ship, &[Cell]) -> bool,
    pub ships_left: fn(&[Ship], &[Cell]) -> usize,
    pub fleet_sunk: fn(&[Ship], &[Cell]) -> bool,
    pub computer_shot: fn(&[Cell], f64) -> Option<Cell>,
    pub cells_around: fn(Cell) -> Vec<Cell>,
}

/// The finished functions.
pub const SOLUTION: Rules = Rules {
    ship_cells: game::ship_cells,
    fits_on_grid: game::fits_on_grid,
    touches_fleet: game::touches_fleet,
    random_fleet: game::random_fleet,
    has_cell: game::has_cell,
    ship_at: game::ship_at,
    is_sunk: game::is_sunk,
    ships_left: game::ships_left,
    fleet_sunk: game::fleet_sunk,
    computer_shot: game::computer_shot,
    cells_around: game::cells_around,
};

pub const META: Meta = Meta {
    id: "seabattle",
    title: "Sea Battle",
    blurb: "Hide your fleet and take turns firing at the computer’s. Sink all its ships before it sinks yours.",
    order: 85,
    icon,
};

/// A corner of the enemy grid: a ship with one square hit, and two misses.
/// The web version's 64 x 64 icon, scaled to rect.
fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    for index in 0..16 {
        let (x, y) = (8.0 + (index % 4) as f32 * 12.0, 8.0 + (index / 4) as f32 * 12.0);
        painter.rect_filled(Rect::from_min_size(at(x, y), vec2(11.0, 11.0) * unit), 2.5 * unit, theme::BOARD_LINE);
    }
    let mut hull = vec![pos2(10.5, 22.5), pos2(37.5, 22.5)];
    hull.extend(shapes::quad(pos2(37.5, 22.5), pos2(41.5, 22.5), pos2(44.0, 28.0), 8));
    hull.extend(shapes::quad(pos2(44.0, 28.0), pos2(41.5, 33.5), pos2(37.5, 33.5), 8));
    hull.push(pos2(10.5, 33.5));
    hull.extend(shapes::quad(pos2(10.5, 33.5), pos2(9.0, 33.5), pos2(9.0, 32.0), 4));
    hull.push(pos2(9.0, 24.0));
    hull.extend(shapes::quad(pos2(9.0, 24.0), pos2(9.0, 22.5), pos2(10.5, 22.5), 4));
    hull.pop();
    let hull = hull.into_iter().map(|point| at(point.x, point.y)).collect();
    painter.add(kit::egui::Shape::convex_polygon(hull, shapes::HULL, Stroke::NONE));
    for x in [13.5, 25.5] {
        painter.circle_filled(at(x, 28.0), 1.6 * unit, shapes::LABEL);
    }
    painter.circle_filled(at(37.5, 28.0), 4.6 * unit, theme::RED);
    shapes::cross(painter, at(37.5, 28.0), 2.1 * unit, 1.6 * unit, theme::RED_INK);
    for (x, y) in [(49.5, 16.0), (25.5, 52.0)] {
        painter.circle_stroke(at(x, y), 2.4 * unit, Stroke::new(1.4 * unit, shapes::SPLASH));
    }
    shapes::aim(painter, at(49.5, 52.0), 3.6 * unit, 6.5 * unit, 3.9 * unit, 1.4 * unit, 1.0);
}

/// The game in the list of games.
pub fn entry() -> Entry {
    Entry { meta: META, make: Box::new(|| Box::new(App::new(SOLUTION))) }
}

/// Learning mode, with the learner's functions.
pub fn learning(rules: Rules) -> kit::learn::Setup<Rules> {
    kit::learn::Setup {
        meta: META,
        folder: "learn/seabattle",
        package: "seabattle-learn",
        steps: steps::steps(),
        rules,
        make: |rules| Box::new(App::new(rules)),
    }
}
