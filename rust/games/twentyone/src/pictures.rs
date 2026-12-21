//! How the cards, the suits and the chip look, drawn as on the web. A card is
//! made of shapes in its own coordinates, turned into one mesh, so it can fly
//! and turn over as a whole.

use std::f32::consts::PI;
use std::sync::{Arc, OnceLock};

use kit::egui::epaint::RectShape;
use kit::egui::text::{LayoutJob, TextFormat};
use kit::egui::{Color32, Galley, Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use kit::{theme, ui};

use crate::model::{SUITS, Suit};

pub const PAPER: Color32 = Color32::from_rgb(251, 252, 253);
pub const BACK: Color32 = Color32::from_rgb(143, 38, 34);
pub const BACK_LINE: Color32 = Color32::from_rgb(217, 100, 92);
const CHIP_MIDDLE: Color32 = Color32::from_rgb(255, 246, 218);
const CHIP_TEXT: Color32 = Color32::from_rgb(74, 50, 0);

/// A suit's color, and a darker ink for its outline and its letters.
pub fn colors(suit: Suit) -> (Color32, Color32) {
    match suit {
        Suit::Spades => (Color32::from_rgb(58, 79, 97), Color32::from_rgb(22, 36, 47)),
        Suit::Hearts => (theme::RED, theme::RED_INK),
        Suit::Diamonds => (theme::BLUE, theme::BLUE_INK),
        Suit::Clubs => (theme::GREEN, theme::GREEN_INK),
    }
}

// Each suit in a 24 × 24 box, as on the web: an outline that starts at a point
// and goes on with lines [x, y] and curves [x1, y1, x2, y2, x, y], and for
// clubs three circles [x, y, radius].
const SPADES: &[&[f32]] = &[
    &[12.0, 2.5],
    &[14.6, 6.0, 21.0, 9.6, 21.0, 14.2],
    &[21.0, 16.8, 19.0, 18.6, 16.6, 18.6],
    &[15.0, 18.6, 13.7, 17.8, 13.0, 16.6],
    &[13.3, 18.6, 14.1, 20.0, 15.8, 21.0],
    &[8.2, 21.0],
    &[9.9, 20.0, 10.7, 18.6, 11.0, 16.6],
    &[10.3, 17.8, 9.0, 18.6, 7.4, 18.6],
    &[5.0, 18.6, 3.0, 16.8, 3.0, 14.2],
    &[3.0, 9.6, 9.4, 6.0, 12.0, 2.5],
];
const HEARTS: &[&[f32]] = &[
    &[12.0, 20.8],
    &[9.0, 17.8, 3.0, 14.0, 3.0, 9.1],
    &[3.0, 6.2, 5.1, 4.0, 7.7, 4.0],
    &[9.6, 4.0, 11.2, 5.1, 12.0, 6.8],
    &[12.8, 5.1, 14.4, 4.0, 16.3, 4.0],
    &[18.9, 4.0, 21.0, 6.2, 21.0, 9.1],
    &[21.0, 14.0, 15.0, 17.8, 12.0, 20.8],
];
const DIAMONDS: &[&[f32]] = &[
    &[12.0, 2.2],
    &[13.9, 5.6, 16.6, 8.8, 19.6, 12.0],
    &[16.6, 15.2, 13.9, 18.4, 12.0, 21.8],
    &[10.1, 18.4, 7.4, 15.2, 4.4, 12.0],
    &[7.4, 8.8, 10.1, 5.6, 12.0, 2.2],
];
const CLUBS: &[&[f32]] = &[
    &[10.9, 12.0],
    &[13.1, 12.0],
    &[13.3, 16.0, 14.3, 18.9, 16.2, 21.0],
    &[7.8, 21.0],
    &[9.7, 18.9, 10.7, 16.0, 10.9, 12.0],
];
const CLUB_CIRCLES: &[[f32; 3]] = &[[12.0, 7.4, 4.3], [7.1, 13.6, 4.3], [16.9, 13.6, 4.3]];

fn outline_data(suit: Suit) -> &'static [&'static [f32]] {
    match suit {
        Suit::Spades => SPADES,
        Suit::Hearts => HEARTS,
        Suit::Diamonds => DIAMONDS,
        Suit::Clubs => CLUBS,
    }
}

fn circles(suit: Suit) -> &'static [[f32; 3]] {
    if suit == Suit::Clubs { CLUB_CIRCLES } else { &[] }
}

/// A suit's outline as points, its curves cut into short lines, and the
/// triangles that fill it.
struct Outline {
    points: Vec<Pos2>,
    triangles: Vec<[u32; 3]>,
}

fn outline(suit: Suit) -> &'static Outline {
    static OUTLINES: OnceLock<[Outline; 4]> = OnceLock::new();
    let outlines = OUTLINES.get_or_init(|| {
        SUITS.map(|suit| {
            let mut points: Vec<Pos2> = Vec::new();
            for segment in outline_data(suit) {
                match **segment {
                    [x, y] => points.push(pos2(x, y)),
                    [x1, y1, x2, y2, x3, y3] => {
                        let start = *points.last().unwrap_or(&pos2(x3, y3));
                        for step in 1..=12 {
                            let t = step as f32 / 12.0;
                            let u = 1.0 - t;
                            let blend = |a: f32, b: f32, c: f32, d: f32| u * u * u * a + 3.0 * u * u * t * b + 3.0 * u * t * t * c + t * t * t * d;
                            points.push(pos2(blend(start.x, x1, x2, x3), blend(start.y, y1, y2, y3)));
                        }
                    }
                    _ => {}
                }
            }
            if points.len() > 1 && points.first() == points.last() {
                points.pop();
            }
            let triangles = triangulate(&points);
            Outline { points, triangles }
        })
    });
    &outlines[suit as usize]
}

/// Triangles that fill a polygon, which may be concave but doesn't cross
/// itself: ear clipping. egui fills only convex shapes by itself.
fn triangulate(points: &[Pos2]) -> Vec<[u32; 3]> {
    let cross = |a: Pos2, b: Pos2, c: Pos2| (b - a).x * (c - b).y - (b - a).y * (c - b).x;
    let area: f32 = (0..points.len()).map(|i| {
        let (a, b) = (points[i], points[(i + 1) % points.len()]);
        a.x * b.y - b.x * a.y
    }).sum();
    let turn = area.signum();
    let inside = |p: Pos2, a: Pos2, b: Pos2, c: Pos2| cross(a, b, p) * turn >= 0.0 && cross(b, c, p) * turn >= 0.0 && cross(c, a, p) * turn >= 0.0;
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut triangles = Vec::new();
    while left.len() > 3 {
        let count = left.len();
        let ear = (0..count).find_map(|i| {
            let (a, b, c) = (left[(i + count - 1) % count], left[i], left[(i + 1) % count]);
            let bend = cross(points[a], points[b], points[c]) * turn;
            if bend.abs() < 1e-6 {
                // A point on a straight line: drop it, it adds nothing.
                return Some((i, None));
            }
            let empty = left.iter().all(|&p| p == a || p == b || p == c || !inside(points[p], points[a], points[b], points[c]));
            (bend > 0.0 && empty).then_some((i, Some([a as u32, b as u32, c as u32])))
        });
        let Some((i, triangle)) = ear else { break };
        triangles.extend(triangle);
        left.remove(i);
    }
    if left.len() == 3 {
        triangles.push([left[0] as u32, left[1] as u32, left[2] as u32]);
    }
    triangles
}

/// Adds a suit with its 24 × 24 box at corner, scale points to a unit. With
/// ink, an outline (ink color, width in the box's units) goes under the fill,
/// so half of it shows.
fn suit_shapes(shapes: &mut Vec<Shape>, suit: Suit, corner: Pos2, scale: f32, fill: Color32, ink: Option<(Color32, f32)>) {
    let at = |p: Pos2| corner + p.to_vec2() * scale;
    let outline = outline(suit);
    let points: Vec<Pos2> = outline.points.iter().map(|p| at(*p)).collect();
    let circles: Vec<(Pos2, f32)> = circles(suit).iter().map(|[x, y, r]| (at(pos2(*x, *y)), r * scale)).collect();
    if let Some((ink, width)) = ink {
        let stroke = Stroke::new(width * scale, ink);
        shapes.push(Shape::closed_line(points.clone(), stroke));
        shapes.extend(circles.iter().map(|(c, r)| Shape::circle_stroke(*c, *r, stroke)));
    }
    let mut mesh = Mesh::default();
    for point in &points {
        mesh.colored_vertex(*point, fill);
    }
    for [a, b, c] in &outline.triangles {
        mesh.add_triangle(*a, *b, *c);
    }
    shapes.push(Shape::mesh(mesh));
    // A thin line of the same color smooths the mesh's edges.
    shapes.push(Shape::closed_line(points, Stroke::new(0.6, fill)));
    shapes.extend(circles.iter().map(|(c, r)| Shape::circle_filled(*c, *r, fill)));
}

/// Bold text, its letters spacing ems apart.
fn galley(painter: &Painter, text: &str, size: f32, color: Color32, spacing: f32) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.append(text, 0.0, TextFormat { font_id: ui::bold(size), color, extra_letter_spacing: spacing * size, ..TextFormat::default() });
    painter.layout_job(job)
}

/// How far below its top a galley's first line sits on.
fn baseline(galley: &Galley) -> f32 {
    galley
        .rows
        .first()
        .and_then(|row| row.row.glyphs.first().map(|glyph| row.pos.y + glyph.pos.y))
        .unwrap_or(galley.size().y * 0.78)
}

/// Bold text with its baseline at y, starting at x, or centered on it.
#[allow(clippy::too_many_arguments)]
fn text_shape(painter: &Painter, text: &str, size: f32, color: Color32, spacing: f32, x: f32, y: f32, centered: bool) -> Shape {
    let galley = galley(painter, text, size, color, spacing);
    let left = if centered { x - galley.size().x / 2.0 } else { x };
    let top = y - baseline(&galley);
    Shape::galley(pos2(left, top), galley, color)
}

/// Bold text on a baseline, centered on x, as one line. For the felt and the chip.
pub fn spaced_text(painter: &Painter, text: &str, size: f32, color: Color32, spacing: f32, center_x: f32, baseline_y: f32) {
    painter.add(text_shape(painter, text, size, color, spacing, center_x, baseline_y, true));
}

/// The parts of a card in its own coordinates, its top-left corner at 0, 0:
/// what goes under, what shows twice (as it is and upside down), and what goes on top.
struct Parts {
    under: Vec<Shape>,
    twice: Vec<Shape>,
    over: Vec<Shape>,
}

/// The front of a card, drawn as the web draws its 50 × 70 box.
fn face(painter: &Painter, rank: u32, suit: Suit, label: &str, width: f32) -> Parts {
    let unit = width / 50.0;
    let (fill, ink) = colors(suit);
    let card = Rect::from_min_size(Pos2::ZERO, vec2(width, width * 1.4));
    let mut parts = Parts { under: vec![Shape::rect_filled(card, 3.5 * unit, PAPER)], twice: Vec::new(), over: Vec::new() };
    // One corner: the label, and the suit under it. The other is the same, upside down.
    parts.twice.push(text_shape(painter, label, 12.5 * unit, ink, -0.06, 4.6 * unit, 13.6 * unit, false));
    suit_shapes(&mut parts.twice, suit, pos2(4.0, 16.2) * unit, 0.36 * unit, fill, None);
    // The middle: a big suit, or a frame with the letter for J, Q and K.
    if (11..=13).contains(&rank) {
        let frame = Rect::from_min_size(pos2(13.5, 11.5) * unit, vec2(23.0, 47.0) * unit);
        parts.under.push(Shape::Rect(RectShape::new(
            frame,
            3.0 * unit,
            theme::mix(PAPER, fill, 0.14),
            Stroke::new(0.7 * unit, ink),
            kit::egui::StrokeKind::Middle,
        )));
        suit_shapes(&mut parts.twice, suit, pos2(20.5, 14.5) * unit, 0.375 * unit, fill, Some((ink, 0.9)));
        parts.over.push(text_shape(painter, label, 19.0 * unit, ink, 0.0, 25.0 * unit, 41.8 * unit, true));
    } else {
        let scale = if rank == 1 { 1.45 } else { 1.05 };
        let corner = pos2(25.0 - 12.0 * scale, 35.0 - 12.0 * scale) * unit;
        suit_shapes(&mut parts.over, suit, corner, scale * unit, fill, Some((ink, 0.9)));
    }
    parts
}

/// Every back is the same: dots inside a white border.
fn back(width: f32) -> Parts {
    let card = Rect::from_min_size(Pos2::ZERO, vec2(width, width * 1.4));
    let radius = width * 0.07;
    let mut under = vec![
        Shape::rect_filled(card, radius, PAPER),
        Shape::rect_filled(card.shrink(width * 0.055), radius - width * 0.055, BACK_LINE),
        Shape::rect_filled(card.shrink(width * 0.075), radius - width * 0.075, BACK),
    ];
    let dot = theme::mix(BACK, theme::WHITE, 0.2);
    for col in -2..=2 {
        for row in -3..=3 {
            let center = card.center() + vec2(col as f32, row as f32) * width * 0.18;
            under.push(Shape::circle_filled(center, width * 0.029, dot));
        }
    }
    Parts { under, twice: Vec::new(), over: Vec::new() }
}

/// A soft shadow under a rounded rectangle.
fn shadow(rect: Rect, radius: f32, drop: f32, alpha: u8) -> Shape {
    Shape::Rect(RectShape::filled(rect.translate(vec2(0.0, drop)), radius, Color32::from_black_alpha(alpha)).with_blur_width(8.0))
}

/// A card at rect, turned away by turned, 0 face up to 1 face down: it gets
/// narrower until it shows its edge, then wider again with its other side.
/// label is what its corners say.
pub fn card(painter: &Painter, rank: u32, suit: Suit, label: &str, rect: Rect, turned: f32) {
    let width = rect.width();
    let parts = if turned > 0.5 { back(width) } else { face(painter, rank, suit, label, width) };
    let local = Rect::from_min_size(Pos2::ZERO, rect.size());
    let ctx = painter.ctx();
    let mut mesh = ui::tessellate(ctx, [vec![shadow(local, width * 0.07, 3.0, 50)], parts.under].concat());
    let mut twice = ui::tessellate(ctx, parts.twice);
    mesh.append_ref(&twice);
    ui::reshape(&mut twice, |p| local.max - p.to_vec2(), 1.0);
    mesh.append(twice);
    mesh.append(ui::tessellate(ctx, parts.over));
    let squeeze = (PI * turned).cos().abs();
    ui::reshape(&mut mesh, |p| pos2(rect.center().x + (p.x - width / 2.0) * squeeze, rect.top() + p.y), 1.0);
    painter.add(Shape::mesh(mesh));
}

/// The back of a card, flat on the table.
pub fn card_back(painter: &Painter, rect: Rect) {
    card(painter, 0, Suit::Spades, "", rect, 1.0);
}

/// Your bet: a yellow chip with white stripes around its edge, in a 40 × 40 box.
pub fn chip(painter: &Painter, center: Pos2, diameter: f32, label: &str) {
    let unit = diameter / 40.0;
    painter.add(shadow(Rect::from_center_size(center, Vec2::splat(diameter)), diameter / 2.0, 2.0, 90));
    painter.circle_filled(center, 19.0 * unit, theme::YELLOW);
    for stripe in 0..8 {
        let start = stripe as f32 * PI / 4.0;
        let points: Vec<Pos2> = (0..=6)
            .map(|step| {
                let angle = start + PI / 8.0 * step as f32 / 6.0;
                center + vec2(angle.cos(), angle.sin()) * 15.5 * unit
            })
            .collect();
        painter.add(Shape::line(points, Stroke::new(3.5 * unit, theme::WHITE)));
    }
    painter.circle(center, 12.0 * unit, CHIP_MIDDLE, Stroke::new(0.8 * unit, theme::YELLOW_INK));
    spaced_text(painter, label, 12.5 * unit, CHIP_TEXT, 0.0, center.x, center.y + 5.0 * unit);
}

/// The game in the list of games: two cards fanned out, a king of hearts
/// behind an ace of spades.
pub fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    for (left, label, suit, turn) in [(11.0, "K", Suit::Hearts, -11.0_f32), (23.0, "A", Suit::Spades, 9.0)] {
        let (fill, ink) = colors(suit);
        let card = Rect::from_min_size(pos2(left, 11.0), vec2(30.0, 42.0));
        let mut shapes = vec![Shape::Rect(RectShape::new(
            card,
            4.0,
            theme::WHITE,
            Stroke::new(1.0, theme::mix(theme::WHITE, Color32::from_rgb(13, 22, 29), 0.35)),
            kit::egui::StrokeKind::Middle,
        ))];
        shapes.push(text_shape(painter, label, 10.0, ink, 0.0, left + 3.5, 22.0, false));
        suit_shapes(&mut shapes, suit, pos2(left + 6.0, 24.0), 0.75, fill, Some((ink, 1.2)));
        // Drawn 64 units wide, turned around (32, 54), then scaled to the icon.
        let mut mesh = ui::tessellate(painter.ctx(), shapes);
        let (sin, cos) = turn.to_radians().sin_cos();
        ui::reshape(
            &mut mesh,
            |p| {
                let d = p - pos2(32.0, 54.0);
                let turned = pos2(32.0 + d.x * cos - d.y * sin, 54.0 + d.x * sin + d.y * cos);
                rect.min + turned.to_vec2() * unit
            },
            1.0,
        );
        painter.add(Shape::mesh(mesh));
    }
}
