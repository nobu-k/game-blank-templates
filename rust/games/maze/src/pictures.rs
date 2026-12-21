//! The pieces of the maze as pictures: the walls, the marker, the digger, the
//! flag, the arrows into new squares and the dots of the way. Sizes are in
//! squares, times unit, the size of a square on the screen.

use std::f32::consts::SQRT_2;

use kit::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use kit::theme;

use crate::model::Direction;

pub const WALL: Color32 = Color32::from_rgb(219, 229, 235);
/// Squares not carved yet.
pub const ROCK: Color32 = Color32::from_rgb(47, 71, 89);

pub fn trail() -> Color32 {
    theme::mix(theme::BOARD, theme::BLUE, 0.3)
}

/// The way the digger can go back.
pub fn dig() -> Color32 {
    theme::mix(theme::BOARD, theme::RED, 0.55)
}

fn opening_color() -> Color32 {
    theme::mix(theme::BOARD, theme::YELLOW, 0.85)
}

/// How thick the walls are, in squares: thinner on bigger squares.
pub fn wall_width(squares: usize) -> f32 {
    (0.04 + squares as f32 * 0.0045).min(0.13)
}

/// A straight line across or down, with round ends.
pub fn bar(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    let half = width / 2.0;
    let rect = Rect::from_two_pos(from, to).expand(half);
    painter.rect_filled(rect, half, color);
}

/// A line in any direction, with round ends.
fn round_line(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    painter.circle_filled(from, width / 2.0, color);
    painter.circle_filled(to, width / 2.0, color);
}

/// You: a yellow ball with a shine.
pub fn marker(painter: &Painter, center: Pos2, unit: f32) {
    painter.circle(center, 0.3 * unit, theme::YELLOW, Stroke::new(0.05 * unit, theme::YELLOW_INK));
    painter.circle_filled(center - vec2(0.09, 0.09) * unit, 0.08 * unit, theme::mix(theme::YELLOW, theme::WHITE, 0.6));
}

/// The digger of a new maze: a red diamond.
pub fn digger(painter: &Painter, center: Pos2, unit: f32) {
    let reach = 0.2 * SQRT_2 * unit;
    let points = vec![center - vec2(0.0, reach), center + vec2(reach, 0.0), center + vec2(0.0, reach), center - vec2(reach, 0.0)];
    painter.add(Shape::convex_polygon(points, theme::RED, Stroke::new(0.05 * unit, theme::RED_INK)));
}

/// The exit: a green square with a flag, in the square whose top-left corner is at.
pub fn exit_flag(painter: &Painter, at: Pos2, unit: f32) {
    let place = |x: f32, y: f32| at + vec2(x, y) * unit;
    painter.rect_filled(Rect::from_min_max(place(0.14, 0.14), place(0.86, 0.86)), 0.14 * unit, theme::GREEN);
    painter.rect_filled(Rect::from_min_max(place(0.36, 0.27), place(0.43, 0.75)), 0.0, theme::GREEN_INK);
    painter.add(Shape::convex_polygon(vec![place(0.43, 0.27), place(0.72, 0.39), place(0.43, 0.51)], theme::GREEN_INK, Stroke::NONE));
}

/// A small arrow pointing in direction, into a square you haven't been to.
pub fn opening(painter: &Painter, center: Pos2, direction: Direction, unit: f32) {
    let (dx, dy) = match direction {
        Direction::Up => (0.0, -1.0),
        Direction::Right => (1.0, 0.0),
        Direction::Down => (0.0, 1.0),
        Direction::Left => (-1.0, 0.0),
    };
    // The arrow points right, turned so that right becomes direction.
    let turned = |x: f32, y: f32| center + vec2(x * dx - y * dy, x * dy + y * dx) * unit;
    let (top, tip, bottom) = (turned(-0.07, -0.11), turned(0.05, 0.0), turned(-0.07, 0.11));
    round_line(painter, top, tip, 0.06 * unit, opening_color());
    round_line(painter, tip, bottom, 0.06 * unit, opening_color());
}

/// One dot of the way to the exit.
pub fn way_dot(painter: &Painter, center: Pos2, unit: f32) {
    painter.circle_filled(center, 0.08 * unit, theme::PURPLE);
}

/// A small maze, four squares wide, with the trail so far, you and the flag.
pub fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let k = rect.width() / 64.0;
    let at = |x: f32, y: f32| pos2(rect.left() + x * k, rect.top() + y * k);
    for (col, row) in [(0.0, 0.0), (1.0, 0.0), (1.0, 1.0)] {
        let square = Rect::from_min_size(at(8.0 + col * 12.0, 8.0 + row * 12.0), vec2(12.0, 12.0) * k);
        painter.rect_filled(square, 0.0, theme::mix(theme::BOARD, theme::BLUE, 0.35));
    }
    painter.rect_filled(Rect::from_min_size(at(46.0, 46.0), vec2(8.0, 8.0) * k), 1.6 * k, theme::GREEN);
    painter.rect_filled(Rect::from_min_size(at(48.4, 47.6), vec2(1.0, 5.0) * k), 0.0, theme::GREEN_INK);
    painter.add(Shape::convex_polygon(vec![at(49.4, 47.6), at(52.6, 48.9), at(49.4, 50.2)], theme::GREEN_INK, Stroke::NONE));
    let walls = [
        ((8.0, 8.0), (56.0, 8.0)),
        ((8.0, 20.0), (20.0, 20.0)),
        ((20.0, 32.0), (32.0, 32.0)),
        ((32.0, 44.0), (44.0, 44.0)),
        ((8.0, 56.0), (56.0, 56.0)),
        ((8.0, 8.0), (8.0, 56.0)),
        ((20.0, 32.0), (20.0, 44.0)),
        ((32.0, 8.0), (32.0, 32.0)),
        ((32.0, 44.0), (32.0, 56.0)),
        ((44.0, 20.0), (44.0, 44.0)),
        ((56.0, 8.0), (56.0, 56.0)),
    ];
    for ((x1, y1), (x2, y2)) in walls {
        bar(painter, at(x1, y1), at(x2, y2), 2.6 * k, WALL);
    }
    painter.circle(at(26.0, 26.0), 3.6 * k, theme::YELLOW, Stroke::new(0.8 * k, theme::YELLOW_INK));
}
