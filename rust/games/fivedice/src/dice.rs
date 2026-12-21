//! Pictures of dice: a die with its pips, the small outlined dice on the score
//! sheet, and the game's icon.

use kit::egui::epaint::RectShape;
use kit::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, vec2};
use kit::{theme, ui};

pub const DIE: Color32 = Color32::from_rgb(247, 249, 250);
pub const PIP: Color32 = Color32::from_rgb(22, 36, 47);

/// Where the pips go on each face, in a 100 × 100 box.
const PIPS: [&[(f32, f32)]; 7] = [
    &[],
    &[(50.0, 50.0)],
    &[(27.0, 27.0), (73.0, 73.0)],
    &[(27.0, 27.0), (50.0, 50.0), (73.0, 73.0)],
    &[(27.0, 27.0), (73.0, 27.0), (27.0, 73.0), (73.0, 73.0)],
    &[(27.0, 27.0), (73.0, 27.0), (50.0, 50.0), (27.0, 73.0), (73.0, 73.0)],
    &[(27.0, 25.0), (73.0, 25.0), (27.0, 50.0), (73.0, 50.0), (27.0, 75.0), (73.0, 75.0)],
];

/// The pips of a face from 1 to 6. Any other face, which only a step in
/// progress can give, has none.
fn pips_of(face: u32) -> Option<&'static [(f32, f32)]> {
    if (1..=6).contains(&face) { Some(PIPS[face as usize]) } else { None }
}

/// The die's body in its 100 × 100 box, and how round its corners are.
fn body(rect: Rect) -> (Rect, f32) {
    let unit = rect.width() / 100.0;
    (rect.shrink(3.0 * unit), 19.0 * unit)
}

/// A die filling rect, as shapes, with its shadow under it: fill is its color,
/// outline how strongly its white outline shows (0 to 1), and pips whether they
/// show yet. A face that isn't 1 to 6 shows as a red number, so a mistake is
/// easy to spot.
pub fn die(painter: &Painter, rect: Rect, face: u32, fill: Color32, outline: f32, pips: bool) -> Vec<Shape> {
    let unit = rect.width() / 100.0;
    let (body, radius) = body(rect);
    let shadow = RectShape::filled(body.shrink(0.5).translate(vec2(0.0, 2.0)), radius, Color32::from_black_alpha(102)).with_blur_width(6.0);
    let stroke = if outline > 0.0 { Stroke::new(6.0 * unit, theme::WHITE.gamma_multiply(outline)) } else { Stroke::NONE };
    let mut shapes = vec![Shape::Rect(shadow), Shape::Rect(RectShape::new(body, radius, fill, stroke, StrokeKind::Middle))];
    if pips {
        match pips_of(face) {
            Some(spots) => shapes.extend(spots.iter().map(|&(x, y)| Shape::circle_filled(rect.min + vec2(x, y) * unit, 9.5 * unit, PIP))),
            None => {
                let galley = painter.layout_no_wrap(face.to_string(), ui::bold((rect.width() * 0.4).round().max(8.0)), theme::RED_INK);
                shapes.push(Shape::galley(rect.center() - galley.size() / 2.0, galley, theme::RED_INK));
            }
        }
    }
    shapes
}

/// A die that hasn't been rolled yet this turn: faint on the table, without pips.
pub fn waiting(rect: Rect) -> Shape {
    let (body, radius) = body(rect);
    Shape::Rect(RectShape::filled(body, radius, theme::mix(theme::BOARD, DIE, 0.18)))
}

/// The small outlined die in front of Ones to Sixes on the sheet.
pub fn mini_die(painter: &Painter, rect: Rect, face: u32, color: Color32) {
    let unit = rect.width() / 100.0;
    let (body, radius) = body(rect);
    painter.rect_stroke(body, radius, Stroke::new(8.0 * unit, color), StrokeKind::Middle);
    for &(x, y) in pips_of(face).unwrap_or_default() {
        painter.circle_filled(rect.min + vec2(x, y) * unit, 9.5 * unit, color);
    }
}

/// Draws shapes turned by degrees (clockwise) and scaled around center, at opacity.
pub fn turned(painter: &Painter, shapes: Vec<Shape>, center: Pos2, degrees: f32, scale: f32, opacity: f32) {
    let mut mesh = ui::tessellate(painter.ctx(), shapes);
    let (sin, cos) = degrees.to_radians().sin_cos();
    ui::reshape(
        &mut mesh,
        |p| {
            let d = (p - center) * scale;
            center + vec2(d.x * cos - d.y * sin, d.x * sin + d.y * cos)
        },
        opacity,
    );
    painter.add(Shape::mesh(mesh));
}

/// Two dice, a white one showing 5 and a kept yellow one showing 3.
pub fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    // Drawn as the web draws it, in a 64 × 64 box.
    let unit = rect.width() / 64.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    #[allow(clippy::type_complexity)]
    let dice: [(f32, f32, f32, f32, Color32, Option<Color32>, &[(f32, f32)], f32); 2] = [
        (8.0, 32.0, -12.0, 24.0, theme::WHITE_PIECE, None, &[(16.0, 16.0), (32.0, 16.0), (24.0, 24.0), (16.0, 32.0), (32.0, 32.0)], 3.3),
        (27.0, 30.0, 14.0, 42.0, theme::YELLOW, Some(theme::BOARD), &[(34.5, 34.5), (42.0, 42.0), (49.5, 49.5)], 3.1),
    ];
    for (corner, size, degrees, center, fill, edge, pips, pip) in dice {
        let stroke = edge.map_or(Stroke::NONE, |color| Stroke::new(2.5 * unit, color));
        let square = Rect::from_min_size(at(corner, corner), vec2(size, size) * unit);
        let mut shapes = vec![Shape::Rect(RectShape::new(square, 7.0 * unit, fill, stroke, StrokeKind::Middle))];
        shapes.extend(pips.iter().map(|&(x, y)| Shape::circle_filled(at(x, y), pip * unit, PIP)));
        turned(painter, shapes, at(center, center), degrees, 1.0, 1.0);
    }
}
