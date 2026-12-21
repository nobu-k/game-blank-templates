//! Echo's pictures: the pads with their symbols, the glow of a lit pad, the
//! ring around the pad that was due, the icon, and a speaker.

use kit::egui::epaint::Shadow;
use kit::egui::{Align2, Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, StrokeKind, Vec2, pos2, vec2};
use kit::{theme, ui};

use crate::pads::{Arrow, CIRCLE_RADIUS, DIAMOND, PADS, STAR, Symbol, TRIANGLE};

/// The dark blue that an unlit pad mixes its color into, as on the web.
const PAD_BASE: Color32 = Color32::from_rgb(27, 43, 56);

/// How a pad looks right now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Dark,
    Hovered,
    Lit,
}

/// amount of color a and the rest of color b, like CSS color-mix().
pub fn mix(a: Color32, b: Color32, amount: f32) -> Color32 {
    let channel = |x: u8, y: u8| (x as f32 * amount + y as f32 * (1.0 - amount)).round() as u8;
    Color32::from_rgb(channel(a.r(), b.r()), channel(a.g(), b.g()), channel(a.b(), b.b()))
}

fn with_alpha(color: Color32, alpha: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), (alpha * 255.0).round() as u8)
}

/// A filled shape whose corners are rounded by a line of the same color
/// around it, as the web version's SVG symbols are.
fn rounded_polygon(painter: &Painter, points: &[Pos2], color: Color32, line: f32, convex: bool) {
    if convex {
        painter.add(Shape::convex_polygon(points.to_vec(), color, Stroke::NONE));
    } else {
        // The star: triangles from its middle to each edge.
        let middle = points.iter().fold(Vec2::ZERO, |sum, point| sum + point.to_vec2()) / points.len() as f32;
        let mut mesh = Mesh::default();
        mesh.colored_vertex(middle.to_pos2(), color);
        for point in points {
            mesh.colored_vertex(*point, color);
        }
        let count = points.len() as u32;
        for index in 0..count {
            mesh.add_triangle(0, 1 + index, 1 + (index + 1) % count);
        }
        painter.add(Shape::mesh(mesh));
    }
    for (index, point) in points.iter().enumerate() {
        painter.line_segment([*point, points[(index + 1) % points.len()]], Stroke::new(line, color));
        painter.circle_filled(*point, line / 2.0, color);
    }
}

/// An arrow like ↑, pointing the way of arrow, length long.
fn arrow(painter: &Painter, direction: Arrow, center: Pos2, length: f32, width: f32, color: Color32) {
    let turn = |v: Vec2| match direction {
        Arrow::Up => v,
        Arrow::Right => vec2(-v.y, v.x),
        Arrow::Down => vec2(-v.x, -v.y),
        Arrow::Left => vec2(v.y, -v.x),
    };
    let half = length / 2.0;
    let head = length * 0.36;
    let stroke = Stroke::new(width, color);
    let at = |x: f32, y: f32| center + turn(vec2(x, y));
    painter.line_segment([at(0.0, half), at(0.0, -half + width * 0.3)], stroke);
    painter.add(Shape::line(vec![at(-head, -half + head), at(0.0, -half), at(head, -half + head)], stroke));
}

/// The glow around a lit pad. Drawn before the pads, so the others cover it.
pub fn glow(painter: &Painter, rect: Rect, pad: usize, blur: f32) {
    let Some(look) = PADS.get(pad) else { return };
    let shadow = Shadow { offset: [0, 0], blur: blur.min(255.0) as u8, spread: 0, color: with_alpha(look.color, 0.8) };
    painter.add(shadow.as_shape(rect, rect.width() * 0.2));
}

/// Pad number pad, filling rect.
pub fn pad(painter: &Painter, rect: Rect, pad: usize, look: Look) {
    let Some(pad_look) = PADS.get(pad) else { return };
    let radius = rect.width() * 0.2;
    let (fill, ink, keys) = if look == Look::Lit {
        painter.rect_filled(rect, radius, pad_look.color);
        painter.rect_stroke(rect, radius, Stroke::new(3.0, mix(theme::WHITE, pad_look.color, 0.5)), StrokeKind::Inside);
        (pad_look.color, pad_look.ink, pad_look.ink)
    } else {
        let fill = mix(pad_look.color, PAD_BASE, if look == Look::Hovered { 0.32 } else { 0.2 });
        // A darker edge along the bottom, under the ring.
        painter.rect_filled(rect, radius, mix(Color32::BLACK, fill, 0.22));
        painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - 4.8)), radius, fill);
        painter.rect_stroke(rect, radius, Stroke::new(2.0, mix(pad_look.color, fill, 0.55)), StrokeKind::Inside);
        (fill, pad_look.color, mix(pad_look.color, theme::WHITE, 0.55))
    };

    // The symbol, 42% as wide as the pad.
    let unit = rect.width() * 0.42 / 24.0;
    let origin = rect.center() - vec2(12.0, 12.0) * unit;
    let place = |points: &[(f32, f32)]| points.iter().map(|&(x, y)| origin + vec2(x, y) * unit).collect::<Vec<Pos2>>();
    match pad_look.symbol {
        Symbol::Circle => {
            painter.circle_filled(rect.center(), (CIRCLE_RADIUS + 0.75) * unit, ink);
        }
        Symbol::Triangle => rounded_polygon(painter, &place(&TRIANGLE), ink, 1.5 * unit, true),
        Symbol::Diamond => rounded_polygon(painter, &place(&DIAMOND), ink, 1.5 * unit, true),
        Symbol::Star => rounded_polygon(painter, &place(&STAR), ink, 1.5 * unit, false),
    }

    // The keys that press the pad, such as "1 ↑", a little see-through.
    let keys = mix(keys, fill, 0.8);
    let size = (rect.width() * 0.07).round().clamp(12.0, 15.0);
    let corner = rect.min + vec2(rect.width() * 0.11, rect.height() * 0.09);
    let digit = painter.text(corner, Align2::LEFT_TOP, (pad + 1).to_string(), ui::bold(size), keys);
    let middle = pos2(digit.right() + size * 0.65, digit.center().y + size * 0.04);
    arrow(painter, pad_look.arrow, middle, size * 0.7, (size * 0.085).max(1.2), keys);
}

/// Points around a rounded rectangle, clockwise from the top left.
fn rounded_outline(rect: Rect, radius: f32) -> Vec<Pos2> {
    let corners = [
        (pos2(rect.right() - radius, rect.top() + radius), -90.0f32),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 90.0),
        (pos2(rect.left() + radius, rect.top() + radius), 180.0),
    ];
    let steps = 16;
    let mut points = Vec::new();
    for (center, start) in corners {
        for step in 0..=steps {
            let angle = (start + 90.0 * step as f32 / steps as f32).to_radians();
            points.push(center + vec2(angle.cos(), angle.sin()) * radius);
        }
    }
    points.push(points[0]);
    points
}

/// The white dashed ring around the pad that was due, 6 pixels outside it.
pub fn dashed_ring(painter: &Painter, pad: Rect, opacity: f32) {
    let ring = pad.expand(6.0);
    let path = rounded_outline(ring.shrink(1.5), ring.width() * 0.23 - 1.5);
    let stroke = Stroke::new(3.0, Color32::WHITE.gamma_multiply(opacity));
    painter.extend(Shape::dashed_line(&path, stroke, 8.0, 5.0));
}

/// A speaker with a cross over its sound, size pixels square.
pub fn speaker_off(painter: &Painter, rect: Rect, color: Color32) {
    let unit = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let line = Stroke::new(2.0 * unit, color);
    for part in [
        vec![at(4.0, 9.5), at(7.5, 9.5), at(7.5, 14.5), at(4.0, 14.5)],
        vec![at(7.5, 9.5), at(12.0, 5.5), at(12.0, 18.5), at(7.5, 14.5)],
    ] {
        painter.add(Shape::convex_polygon(part, color, Stroke::NONE));
    }
    let outline = [at(4.0, 9.5), at(7.5, 9.5), at(12.0, 5.5), at(12.0, 18.5), at(7.5, 14.5), at(4.0, 14.5)];
    for (index, point) in outline.iter().enumerate() {
        painter.line_segment([*point, outline[(index + 1) % outline.len()]], line);
        painter.circle_filled(*point, unit, color);
    }
    painter.line_segment([at(15.5, 9.5), at(20.5, 14.5)], line);
    painter.line_segment([at(20.5, 9.5), at(15.5, 14.5)], line);
}

/// The web version's icon: the four pads, with the blue one lit, in a 64 by 64 box.
pub fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    let lit = 1;
    for (index, look) in PADS.iter().enumerate() {
        let corner = rect.min + vec2(9.0 + (index % 2) as f32 * 25.0, 9.0 + (index / 2) as f32 * 25.0) * unit;
        let is_lit = index == lit;
        if is_lit {
            let glow = Rect::from_min_size(corner - vec2(2.5, 2.5) * unit, vec2(26.0, 26.0) * unit);
            painter.rect_filled(glow, 7.0 * unit, with_alpha(look.color, 0.35));
        }
        let face = Rect::from_min_size(corner, vec2(21.0, 21.0) * unit);
        painter.rect_filled(face, 5.0 * unit, if is_lit { look.color } else { with_alpha(look.color, 0.35) });
        let ink = if is_lit { look.ink } else { look.color };
        let scale = 0.6 * unit;
        let origin = corner + vec2(3.3, 3.3) * unit;
        let place = |points: &[(f32, f32)]| points.iter().map(|&(x, y)| origin + vec2(x, y) * scale).collect::<Vec<Pos2>>();
        match look.symbol {
            Symbol::Circle => {
                painter.circle_filled(origin + vec2(12.0, 12.0) * scale, CIRCLE_RADIUS * scale, ink);
            }
            Symbol::Triangle => {
                painter.add(Shape::convex_polygon(place(&TRIANGLE), ink, Stroke::NONE));
            }
            Symbol::Diamond => {
                painter.add(Shape::convex_polygon(place(&DIAMOND), ink, Stroke::NONE));
            }
            Symbol::Star => rounded_polygon(painter, &place(&STAR), ink, 0.1, false),
        }
    }
}
