//! How each color looks, and the words for colors and codes on the screen.

use std::f32::consts::{PI, TAU};

use kit::egui::epaint::Mesh;
use kit::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use kit::theme;

/// The white of the web version's pegs, and the gray of the star drawn on them.
pub const WHITE: Color32 = Color32::from_rgb(242, 245, 247);
pub const WHITE_INK: Color32 = Color32::from_rgb(91, 102, 111);

pub const NAMES: [&str; 6] = ["red", "yellow", "blue", "green", "purple", "white"];

/// Each color's fill, and the darker ink of its symbol.
pub const FILLS: [(Color32, Color32); 6] = [
    theme::PIECES[0],
    theme::PIECES[1],
    theme::PIECES[2],
    theme::PIECES[3],
    theme::PIECES[4],
    (WHITE, WHITE_INK),
];

// Each color also has its own symbol, so color is never the only cue. They are
// drawn on a peg 24 units across, as in the web version.
const DIAMOND: [(f32, f32); 4] = [(12.0, 4.8), (19.2, 12.0), (12.0, 19.2), (4.8, 12.0)];
const SQUARE: [(f32, f32); 4] = [(7.2, 7.2), (16.8, 7.2), (16.8, 16.8), (7.2, 16.8)];
const TRIANGLE: [(f32, f32); 3] = [(12.0, 4.6), (18.6, 16.2), (5.4, 16.2)];
const STAR: [(f32, f32); 10] = [
    (12.0, 5.2),
    (13.82, 10.09),
    (19.04, 10.31),
    (14.95, 13.56),
    (16.35, 18.59),
    (12.0, 15.7),
    (7.65, 18.59),
    (9.05, 13.56),
    (4.96, 10.31),
    (10.18, 10.09),
];

pub fn color_name(color: usize) -> String {
    NAMES.get(color).map_or_else(|| format!("color {color}"), |name| name.to_string())
}

/// Such as "red, blue, blue, white".
pub fn describe_code(code: &[usize]) -> String {
    code.iter().map(|&color| color_name(color)).collect::<Vec<_>>().join(", ")
}

fn ring(at: impl Fn(f32, f32) -> Pos2, cx: f32, cy: f32, radius: f32, points: usize) -> Vec<Pos2> {
    (0..points)
        .map(|k| {
            let angle = k as f32 / points as f32 * TAU;
            at(cx + radius * angle.cos(), cy + radius * angle.sin())
        })
        .collect()
}

/// Draws a round peg size pixels across around center, with its color's symbol,
/// squeezed by scale and faded to alpha. A number that isn't a color gets a blank peg.
pub fn draw_peg(painter: &Painter, color: Option<usize>, center: Pos2, size: f32, scale: Vec2, alpha: f32) {
    if size <= 0.0 || alpha <= 0.0 || scale.x <= 0.01 || scale.y <= 0.01 {
        return;
    }
    let unit = size / 24.0;
    let at = |x: f32, y: f32| pos2(center.x + (x - 12.0) * unit * scale.x, center.y + (y - 12.0) * unit * scale.y);
    let look = color.and_then(|color| FILLS.get(color).copied());
    let fill = look.map_or(theme::BOARD_LINE, |(fill, _)| fill).gamma_multiply(alpha);
    let edge = Stroke::new(unit, Color32::from_black_alpha(46).gamma_multiply(alpha));
    painter.add(Shape::convex_polygon(ring(at, 12.0, 12.0, 12.0, 48), fill, edge));
    let Some((_, ink)) = look else { return };
    let ink = ink.gamma_multiply(alpha);
    let polygon = |points: &[(f32, f32)]| Shape::convex_polygon(points.iter().map(|&(x, y)| at(x, y)).collect(), ink, Stroke::NONE);
    match color {
        Some(0) => {
            painter.add(Shape::convex_polygon(ring(at, 12.0, 12.0, 5.5, 32), ink, Stroke::NONE));
        }
        Some(1) => {
            painter.add(polygon(&DIAMOND));
        }
        Some(2) => {
            painter.add(polygon(&SQUARE));
        }
        Some(3) => {
            painter.add(polygon(&TRIANGLE));
        }
        Some(4) => {
            painter.add(polygon(&[(10.2, 5.2), (13.8, 5.2), (13.8, 18.8), (10.2, 18.8)]));
            painter.add(polygon(&[(5.2, 10.2), (18.8, 10.2), (18.8, 13.8), (5.2, 13.8)]));
        }
        _ => {
            // The star isn't convex: a fan of triangles from its middle, with a thin edge to smooth it.
            let points: Vec<Pos2> = STAR.iter().map(|&(x, y)| at(x, y)).collect();
            let mut mesh = Mesh::default();
            mesh.colored_vertex(at(12.0, 12.0), ink);
            for point in &points {
                mesh.colored_vertex(*point, ink);
            }
            let count = points.len() as u32;
            for index in 0..count {
                mesh.add_triangle(0, 1 + index, 1 + (index + 1) % count);
            }
            painter.add(Shape::mesh(mesh));
            painter.add(Shape::closed_line(points, Stroke::new(0.6, ink)));
        }
    }
}

/// A line through points with round ends.
fn round_line(painter: &Painter, points: Vec<Pos2>, stroke: Stroke) {
    for end in [points[0], points[points.len() - 1]] {
        painter.circle_filled(end, stroke.width / 2.0, stroke.color);
    }
    painter.add(Shape::line(points, stroke));
}

/// The padlock in front of the hidden code, open once the code shows. rect is its 24-unit box.
pub fn draw_lock(painter: &Painter, rect: Rect, open: bool, color: Color32) {
    let unit = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let end = if open { TAU - (1.7f32).atan2(3.6) } else { TAU };
    let mut shackle = vec![at(8.0, 11.0), at(8.0, 7.5)];
    for k in 0..=16 {
        let angle = PI + (end - PI) * k as f32 / 16.0;
        shackle.push(at(12.0 + 4.0 * angle.cos(), 7.5 + 4.0 * angle.sin()));
    }
    if !open {
        shackle.push(at(16.0, 11.0));
    }
    round_line(painter, shackle, Stroke::new(2.0 * unit, color));
    painter.rect_filled(Rect::from_min_max(at(5.5, 11.0), at(18.5, 20.0)), 2.0 * unit, color);
}

/// A backspace key with a cross on it, for taking a peg back. rect is its 24-unit box.
pub fn draw_back(painter: &Painter, rect: Rect, color: Color32) {
    let unit = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let stroke = Stroke::new(1.8 * unit, color);
    let mut outline = vec![at(9.0, 5.5)];
    for k in 0..=4 {
        let angle = PI / 2.0 * k as f32 / 4.0;
        outline.push(at(19.0 + 1.5 * angle.sin(), 7.0 - 1.5 * angle.cos()));
    }
    for k in 0..=4 {
        let angle = PI / 2.0 * k as f32 / 4.0;
        outline.push(at(19.0 + 1.5 * angle.cos(), 17.0 + 1.5 * angle.sin()));
    }
    outline.extend([at(9.0, 18.5), at(3.5, 12.0)]);
    painter.add(Shape::closed_line(outline, stroke));
    round_line(painter, vec![at(11.5, 9.5), at(16.5, 14.5)], stroke);
    round_line(painter, vec![at(16.5, 9.5), at(11.5, 14.5)], stroke);
}
