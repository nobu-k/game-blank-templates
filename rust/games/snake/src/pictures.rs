//! The snake's head, its body, the apple and the icon, drawn from the web
//! version's SVG pictures. The head and the apple are in a 24 by 24 box.

use kit::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use kit::theme;

use crate::model::Direction;

/// A body part on every other cell is a little darker: 84% green, 16% ink.
pub const BODY_DARK: Color32 = Color32::from_rgb(54, 161, 106);

const HEAD_EYES_SHUT: &str = "M12.6 5.1l4.8 4.8m0-4.8l-4.8 4.8M12.6 14.1l4.8 4.8m0-4.8l-4.8 4.8";
const APPLE_STEM: &str = "M12 8.5c0-2 .5-3.6 1.8-5";
const APPLE_LEAF: &str = "M13.4 5.6c.6-2.2 2.6-3.4 5.4-3.1-.6 2.3-2.6 3.5-5.4 3.1z";
const APPLE: &str = "M12 8.2c1.6-1.3 4.2-1.6 6 0 2.4 2.2 1.7 7-.6 10-1.4 1.9-3.3 2.6-5.4 1.7-2.1.9-4 .2-5.4-1.7-2.3-3-3-7.8-.6-10 1.8-1.6 4.4-1.3 6 0z";
const ICON_STEM: &str = "M12.5 41c0-1.4.4-2.4 1.2-3.2";

enum Token {
    Command(char),
    Number(f32),
}

fn tokens(d: &str) -> Vec<Token> {
    let chars: Vec<char> = d.chars().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < chars.len() {
        let c = chars[i];
        if c.is_ascii_alphabetic() {
            out.push(Token::Command(c));
            i += 1;
        } else if c == '-' || c == '+' || c == '.' || c.is_ascii_digit() {
            let start = i;
            let mut seen_dot = c == '.';
            i += 1;
            while i < chars.len() && (chars[i].is_ascii_digit() || (chars[i] == '.' && !seen_dot)) {
                seen_dot |= chars[i] == '.';
                i += 1;
            }
            out.push(Token::Number(chars[start..i].iter().collect::<String>().parse().unwrap_or(0.0)));
        } else {
            i += 1;
        }
    }
    out
}

/// The parts of an SVG path made of M, L, C and Z commands, as lists of points.
pub fn svg_path(d: &str) -> Vec<Vec<Pos2>> {
    let tokens = tokens(d);
    let mut parts = Vec::new();
    let mut points: Vec<Pos2> = Vec::new();
    let mut at = Pos2::ZERO;
    let mut command = 'M';
    let mut index = 0;
    while index < tokens.len() {
        if let Token::Command(c) = tokens[index] {
            command = c;
            index += 1;
            if (c == 'z' || c == 'Z')
                && let Some(first) = points.first()
            {
                at = *first;
            }
            continue;
        }
        let count = if command.eq_ignore_ascii_case(&'c') { 6 } else { 2 };
        let values: Vec<f32> = tokens[index..(index + count).min(tokens.len())]
            .iter()
            .map(|token| if let Token::Number(value) = token { *value } else { 0.0 })
            .collect();
        index += count;
        if values.len() < count {
            break;
        }
        let origin = if command.is_ascii_lowercase() { at.to_vec2() } else { Vec2::ZERO };
        let point = |i: usize| pos2(values[i], values[i + 1]) + origin;
        match command.to_ascii_uppercase() {
            'M' => {
                if !points.is_empty() {
                    parts.push(std::mem::take(&mut points));
                }
                at = point(0);
                points.push(at);
                // More numbers after a move are lines.
                command = if command == 'm' { 'l' } else { 'L' };
            }
            'L' => {
                at = point(0);
                points.push(at);
            }
            _ => {
                let (a, b, c) = (point(0), point(2), point(4));
                for step in 1..=10 {
                    let t = step as f32 / 10.0;
                    let u = 1.0 - t;
                    let mix = at.to_vec2() * (u * u * u) + a.to_vec2() * (3.0 * u * u * t) + b.to_vec2() * (3.0 * u * t * t) + c.to_vec2() * (t * t * t);
                    points.push(mix.to_pos2());
                }
                at = c;
            }
        }
    }
    if !points.is_empty() {
        parts.push(points);
    }
    parts
}

/// A line through points, with round ends and joins.
fn stroke(painter: &Painter, points: Vec<Pos2>, width: f32, color: Color32) {
    for point in &points {
        painter.circle_filled(*point, width / 2.0, color);
    }
    painter.add(Shape::line(points, Stroke::new(width, color)));
}

/// A shape that is round enough around center: filled as a fan of triangles,
/// with a thin outline for smooth edges.
fn fill_around(painter: &Painter, center: Pos2, points: Vec<Pos2>, color: Color32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color);
    for point in &points {
        mesh.colored_vertex(*point, color);
    }
    let count = points.len() as u32;
    for i in 0..count {
        mesh.add_triangle(0, 1 + i, 1 + (i + 1) % count);
    }
    painter.add(Shape::mesh(mesh));
    painter.add(Shape::closed_line(points, Stroke::new(1.0, color)));
}

/// How far the head is turned clockwise from facing right, in degrees.
fn angle(direction: Direction) -> f32 {
    match direction {
        Direction::Right => 0.0,
        Direction::Down => 90.0,
        Direction::Left => 180.0,
        Direction::Up => 270.0,
    }
}

/// The head, size pixels wide, facing the way it goes.
pub fn head(painter: &Painter, center: Pos2, size: f32, facing: Direction, eyes_shut: bool) {
    let unit = size / 24.0;
    let (sin, cos) = angle(facing).to_radians().sin_cos();
    let place = |x: f32, y: f32| {
        let (dx, dy) = (x - 12.0, y - 12.0);
        center + vec2(dx * cos - dy * sin, dx * sin + dy * cos) * unit
    };
    painter.rect_filled(Rect::from_center_size(center, vec2(22.0, 22.0) * unit), 9.0 * unit, theme::GREEN);
    if eyes_shut {
        for line in svg_path(HEAD_EYES_SHUT) {
            stroke(painter, line.iter().map(|point| place(point.x, point.y)).collect(), 2.0 * unit, theme::BOARD);
        }
    } else {
        for y in [7.5, 16.5] {
            painter.circle_filled(place(15.0, y), 3.3 * unit, theme::WHITE);
            painter.circle_filled(place(16.3, y), 1.7 * unit, theme::BOARD);
        }
    }
}

/// A part of the body, shrunk by scale toward the tip of the tail.
pub fn body(painter: &Painter, center: Pos2, size: f32, dark: bool, scale: f32) {
    let side = size * scale;
    painter.rect_filled(Rect::from_center_size(center, vec2(side, side)), side * 0.3, if dark { BODY_DARK } else { theme::GREEN });
}

pub fn apple(painter: &Painter, center: Pos2, size: f32) {
    let unit = size / 24.0;
    let place = |point: Pos2| center + (point - pos2(12.0, 12.0)) * unit;
    let placed = |d: &str| -> Vec<Vec<Pos2>> { svg_path(d).into_iter().map(|part| part.into_iter().map(place).collect()).collect() };
    for line in placed(APPLE_STEM) {
        stroke(painter, line, 1.6 * unit, theme::YELLOW_INK);
    }
    for leaf in placed(APPLE_LEAF) {
        painter.add(Shape::convex_polygon(leaf, theme::GREEN, Stroke::NONE));
    }
    for body in placed(APPLE) {
        fill_around(painter, place(pos2(12.0, 14.0)), body, theme::RED);
    }
    painter.add(Shape::ellipse_filled(place(pos2(8.6, 11.6)), vec2(1.4, 2.3) * unit, Color32::from_rgba_unmultiplied(255, 255, 255, 115)));
}

/// The web version's icon: a snake looking left at an apple, in a 64 by 64 box.
pub fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let x = |col: f32| 6.5 + col * 13.0;
    let y = |row: f32| 13.0 + row * 13.0;
    // From the tail to the neck, as column, row and size.
    for (col, row, size) in [(0.0, 0.0, 0.7), (1.0, 0.0, 0.85), (2.0, 0.0, 1.0), (3.0, 0.0, 1.0), (3.0, 1.0, 1.0), (3.0, 2.0, 1.0)] {
        let part = Rect::from_min_size(at(x(col) + 6.0 - 6.0 * size, y(row) + 6.0 - 6.0 * size), vec2(12.0, 12.0) * size * unit);
        painter.rect_filled(part, 3.6 * size * unit, theme::GREEN);
    }
    // The head, looking left at the apple
    painter.rect_filled(Rect::from_min_size(at(x(2.0), y(2.0)), vec2(12.0, 12.0) * unit), 5.0 * unit, theme::GREEN);
    for dy in [3.6, 8.4] {
        painter.circle_filled(at(x(2.0) + 4.0, y(2.0) + dy), 2.0 * unit, theme::WHITE);
        painter.circle_filled(at(x(2.0) + 3.2, y(2.0) + dy), 1.0 * unit, theme::BOARD);
    }
    painter.circle_filled(at(x(0.0) + 6.0, y(2.0) + 6.8), 5.4 * unit, theme::RED);
    for line in svg_path(ICON_STEM) {
        stroke(painter, line.iter().map(|point| at(point.x, point.y)).collect(), 1.3 * unit, theme::YELLOW_INK);
    }
    let (sin, cos) = (-25f32).to_radians().sin_cos();
    let leaf = (0..24)
        .map(|i| {
            let t = i as f32 / 24.0 * std::f32::consts::TAU;
            let (dx, dy) = (2.4 * t.cos(), 1.2 * t.sin());
            at(x(0.0) + 9.0 + dx * cos - dy * sin, y(2.0) - 0.4 + dx * sin + dy * cos)
        })
        .collect();
    painter.add(Shape::convex_polygon(leaf, theme::GREEN, Stroke::NONE));
}
