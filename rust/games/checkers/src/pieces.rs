//! The pieces, drawn as the web version's 24 x 24 pictures. Yellow plays solid
//! pieces and blue plays rings, so the two differ in shape, not only in color.
//! A king stands on a second piece and wears a crown.

use kit::egui::{Color32, Mesh, Painter, Pos2, Rect, Shape, Stroke, vec2};
use kit::theme;

use crate::model::{Piece, Player};

/// The dark squares, which the pieces stand on, and the light ones.
pub const SQUARE_DARK: Color32 = Color32::from_rgb(23, 38, 50);
pub const SQUARE_LIGHT: Color32 = Color32::from_rgb(50, 75, 96);

/// A crown, in the 24 x 24 box of a piece; the middle it grows from; and a
/// point inside it from which every corner can be seen, to fill it from.
const CROWN: [(f32, f32); 7] = [(8.6, 13.3), (8.0, 8.3), (10.3, 10.4), (12.0, 7.5), (13.7, 10.4), (16.0, 8.3), (15.4, 13.3)];
const CROWN_MIDDLE: (f32, f32) = (12.0, 10.4);
const CROWN_INSIDE: (f32, f32) = (12.0, 12.5);
/// Where the bodies of a plain piece, a king and the piece under a king stand.
const PLAIN_MIDDLE: f32 = 12.0;
const KING_MIDDLE: f32 = 10.5;
const BASE_MIDDLE: f32 = 13.5;
const RADIUS: f32 = 10.0;

/// How a piece is drawn, besides its size and place.
#[derive(Clone, Copy)]
pub struct Look {
    /// How opaque it is, from 0 to 1.
    pub alpha: f32,
    /// How far a new king's crown and lower piece have come in, from 0 to 1:
    /// from nothing, at 1.8 times their size.
    pub crown: f32,
    /// The shadow under it: None, a small one, or a bigger one further down for a piece picked up.
    pub shadow: Option<bool>,
    /// A little lighter, as under the mouse.
    pub bright: bool,
}

impl Look {
    pub const SOLID: Look = Look { alpha: 1.0, crown: 1.0, shadow: Some(false), bright: false };
    pub const FLAT: Look = Look { alpha: 1.0, crown: 1.0, shadow: None, bright: false };
}

fn colors(player: Player) -> (Color32, Color32) {
    match player {
        Player::Yellow => (theme::YELLOW, theme::YELLOW_INK),
        Player::Blue => (theme::BLUE, theme::BLUE_INK),
    }
}

/// Fills the polygon through points, which every point can be seen from
/// inside, from inside: egui fills only convex polygons by themselves. A line
/// around it smooths its edges.
pub fn fill_star(painter: &Painter, points: &[Pos2], inside: Pos2, fill: Color32, edge: Color32, width: f32) {
    let mut mesh = Mesh::default();
    mesh.colored_vertex(inside, fill);
    for &point in points {
        mesh.colored_vertex(point, fill);
    }
    let count = points.len() as u32;
    for index in 0..count {
        mesh.add_triangle(0, 1 + index, 1 + (index + 1) % count);
    }
    painter.add(Shape::mesh(mesh));
    let (color, width) = if width > 0.0 { (edge, width) } else { (fill, 0.6) };
    let mut outline = points.to_vec();
    outline.push(points[0]);
    painter.add(Shape::line(outline, Stroke::new(width, color)));
}

/// A circle's outline width wide, with radius to the middle of the line, as
/// SVG and CSS draw it. (egui's circle_stroke draws the line outside radius.)
pub fn ring(painter: &Painter, center: Pos2, radius: f32, width: f32, color: Color32) {
    painter.circle_stroke(center, (radius - width / 2.0).max(0.0), Stroke::new(width, color));
}

/// A soft shadow of a body around center, blur pixels wide: a disc for yellow,
/// a ring for blue, so that the hole in a ring stays clear. Rings of fading
/// strength stand in for a blur.
fn shadow(painter: &Painter, player: Player, center: Pos2, unit: f32, blur: f32, alpha: f32) {
    const LAYERS: usize = 4;
    let color = Color32::from_black_alpha((255.0 * alpha / LAYERS as f32 * 1.6).min(255.0) as u8);
    for layer in 0..LAYERS {
        let spread = blur * (layer as f32 / (LAYERS - 1) as f32 - 0.5) * 2.0;
        match player {
            Player::Yellow => {
                painter.circle_filled(center, (RADIUS * unit + spread).max(0.0), color);
            }
            Player::Blue => ring(painter, center, 7.7 * unit, (4.6 * unit + 2.0 * spread).max(0.0), color),
        }
    }
}

/// A piece's body around center: a disc for yellow, a ring for blue, fill with a thin edge.
fn body(painter: &Painter, player: Player, center: Pos2, unit: f32, fill: Color32, edge: Color32, groove: bool) {
    match player {
        Player::Yellow => {
            painter.circle_filled(center, (RADIUS - 0.375) * unit, fill);
            ring(painter, center, RADIUS * unit, 0.75 * unit, edge);
            if groove {
                // The groove around the middle of a yellow piece.
                ring(painter, center, 6.4 * unit, 1.25 * unit, edge);
            }
        }
        Player::Blue => {
            ring(painter, center, 7.7 * unit, 4.6 * unit, fill);
            ring(painter, center, RADIUS * unit, 0.75 * unit, edge);
            ring(painter, center, 5.4 * unit, 0.75 * unit, edge);
        }
    }
}

/// Draws piece size pixels across around center.
pub fn draw_piece(painter: &Painter, piece: Piece, center: Pos2, size: f32, look: Look) {
    if size < 1.0 || look.alpha <= 0.0 {
        return;
    }
    let unit = size / 24.0;
    let fade = |color: Color32, alpha: f32| {
        let color = if look.bright { theme::mix(color, Color32::WHITE, 0.08) } else { color };
        if alpha >= 1.0 { color } else { color.gamma_multiply(alpha.max(0.0)) }
    };
    let at = |x: f32, y: f32| center + vec2(x - 12.0, y - 12.0) * unit;
    let (color, ink) = colors(piece.player);
    let crown = look.crown.clamp(0.0, 1.5);
    let grow = 1.8 - 0.8 * crown;
    let extra = look.alpha * crown.min(1.0);

    if let Some(lifted) = look.shadow {
        let (offset, blur, alpha) = if lifted { (6.0, 6.0, 0.5) } else { (2.0, 2.0, 0.45) };
        let middles: &[f32] = if piece.is_king { &[BASE_MIDDLE, KING_MIDDLE] } else { &[PLAIN_MIDDLE] };
        for &middle in middles {
            shadow(painter, piece.player, at(12.0, middle) + vec2(0.0, offset), unit, blur, alpha * look.alpha / middles.len() as f32);
        }
    }
    if piece.is_king {
        if extra > 0.0 {
            body(painter, piece.player, at(12.0, BASE_MIDDLE), unit * grow, fade(ink, extra), fade(ink, extra), false);
        }
        body(painter, piece.player, at(12.0, KING_MIDDLE), unit, fade(color, look.alpha), fade(ink, look.alpha), true);
        if extra > 0.0 {
            let (mx, my) = CROWN_MIDDLE;
            let place = |(x, y): (f32, f32)| at(mx + (x - mx) * grow, my + (y - my) * grow);
            let points: Vec<Pos2> = CROWN.iter().map(|&point| place(point)).collect();
            let inside = place(CROWN_INSIDE);
            match piece.player {
                Player::Yellow => fill_star(painter, &points, inside, fade(ink, extra), Color32::TRANSPARENT, 0.0),
                Player::Blue => fill_star(painter, &points, inside, fade(color, extra), fade(ink, extra), 0.6 * unit * grow),
            }
        }
    } else {
        body(painter, piece.player, at(12.0, PLAIN_MIDDLE), unit, fade(color, look.alpha), fade(ink, look.alpha), true);
    }
}

/// piece, size pixels across, on a dark square with rounded corners: the one
/// beside each name, and on the result panel.
pub fn draw_badge(painter: &Painter, piece: Piece, rect: Rect, radius: f32, size: f32) {
    painter.rect_filled(rect, radius, theme::BOARD);
    draw_piece(painter, piece, rect.center(), size, Look::FLAT);
}
