//! What the picture numbers look like: each one a shape and a color. No two
//! pictures have the same shape, so color is never the only cue.
//!
//! The first five are the shared piece symbols. The rest are drawn here, from
//! outlines in a 24 × 24 box, the same as in the web version.

use std::f32::consts::TAU;
use std::sync::OnceLock;

use kit::egui::{Mesh, Painter, Pos2, Rect, Shape, Stroke, Vec2, pos2, vec2};
use kit::theme;
use kit::ui;

pub const COLOR_NAMES: [&str; 5] = ["red", "yellow", "blue", "green", "purple"];
const RED: usize = 0;
const YELLOW: usize = 1;
const BLUE: usize = 2;
const GREEN: usize = 3;
const PURPLE: usize = 4;

/// How a picture is drawn.
#[derive(Clone, Copy)]
pub enum Look {
    /// One of the shared symbols.
    Symbol(ui::Shape),
    /// An outline in a 24 × 24 box.
    Outline(&'static [(f32, f32)]),
    /// A thick ring.
    Ring,
    /// Four overlapping circles.
    Clover,
}

#[derive(Clone, Copy)]
pub struct Picture {
    pub name: &'static str,
    /// An index into theme::PIECES and COLOR_NAMES.
    pub color: usize,
    pub look: Look,
}

const fn picture(name: &'static str, color: usize, look: Look) -> Picture {
    Picture { name, color, look }
}

const STAR: &[(f32, f32)] = &[(12.0, 3.3), (14.29, 9.74), (21.13, 9.93), (15.71, 14.11), (17.64, 20.67), (12.0, 16.8), (6.36, 20.67), (8.29, 14.11), (2.87, 9.93), (9.71, 9.74)];
const HEART: &[(f32, f32)] = &[(12.0, 20.5), (11.03, 19.76), (9.96, 18.92), (8.84, 17.99), (7.71, 16.97), (6.63, 15.86), (5.63, 14.68), (4.77, 13.41), (4.1, 12.07), (3.66, 10.67), (3.5, 9.2), (3.61, 8.15), (3.97, 7.16), (4.56, 6.29), (5.34, 5.59), (6.27, 5.1), (7.3, 4.85), (8.35, 4.85), (9.37, 5.12), (10.29, 5.62), (11.07, 6.33), (11.65, 7.21), (12.0, 8.2), (12.35, 7.21), (12.93, 6.33), (13.71, 5.62), (14.63, 5.12), (15.65, 4.85), (16.7, 4.85), (17.73, 5.1), (18.66, 5.59), (19.44, 6.29), (20.03, 7.16), (20.39, 8.15), (20.5, 9.2), (20.34, 10.67), (19.9, 12.07), (19.23, 13.41), (18.37, 14.68), (17.38, 15.86), (16.29, 16.97), (15.16, 17.99), (14.04, 18.92), (12.97, 19.76)];
const MOON: &[(f32, f32)] = &[(10.4, 4.07), (8.32, 4.62), (6.45, 5.67), (4.89, 7.15), (3.76, 8.98), (3.13, 11.04), (3.03, 13.18), (3.47, 15.29), (4.43, 17.21), (5.84, 18.84), (7.61, 20.05), (9.63, 20.79), (11.77, 20.99), (13.89, 20.66), (15.86, 19.8), (17.55, 18.47), (18.86, 16.76), (19.69, 14.78), (18.02, 15.51), (16.22, 15.8), (14.41, 15.62), (12.7, 15.0), (11.2, 13.97), (10.0, 12.59), (9.2, 10.96), (8.82, 9.18), (8.9, 7.36), (9.44, 5.62)];
const HEXAGON: &[(f32, f32)] = &[(12.0, 2.8), (19.97, 7.4), (19.97, 16.6), (12.0, 21.2), (4.03, 16.6), (4.03, 7.4)];
const DROP: &[(f32, f32)] = &[(12.0, 2.8), (11.28, 3.9), (10.45, 5.03), (9.56, 6.18), (8.66, 7.36), (7.78, 8.55), (6.96, 9.76), (6.25, 10.97), (5.7, 12.18), (5.33, 13.39), (5.2, 14.6), (5.43, 16.36), (6.11, 18.0), (7.19, 19.41), (8.6, 20.49), (10.24, 21.17), (12.0, 21.4), (13.76, 21.17), (15.4, 20.49), (16.81, 19.41), (17.89, 18.0), (18.57, 16.36), (18.8, 14.6), (18.67, 13.39), (18.3, 12.18), (17.75, 10.97), (17.04, 9.76), (16.23, 8.55), (15.34, 7.36), (14.44, 6.18), (13.55, 5.03), (12.72, 3.9)];
const LIGHTNING: &[(f32, f32)] = &[(14.0, 2.5), (5.0, 13.5), (11.2, 13.5), (9.5, 21.5), (19.0, 10.0), (12.7, 10.0)];
const CROSS: &[(f32, f32)] = &[(7.05, 3.5), (12.0, 8.45), (16.95, 3.5), (20.5, 7.05), (15.55, 12.0), (20.5, 16.95), (16.95, 20.5), (12.0, 15.55), (7.05, 20.5), (3.5, 16.95), (8.45, 12.0), (3.5, 7.05)];
const ARROW: &[(f32, f32)] = &[(12.0, 2.5), (20.5, 11.0), (15.25, 11.0), (15.25, 21.5), (8.75, 21.5), (8.75, 11.0), (3.5, 11.0)];
const LEAF: &[(f32, f32)] = &[(4.0, 20.0), (4.16, 17.24), (4.66, 14.69), (5.47, 12.35), (6.61, 10.26), (8.06, 8.44), (9.83, 6.9), (11.91, 5.66), (14.3, 4.75), (17.0, 4.19), (20.0, 4.0), (19.81, 7.0), (19.25, 9.7), (18.34, 12.09), (17.1, 14.17), (15.56, 15.94), (13.74, 17.39), (11.65, 18.53), (9.31, 19.34), (6.76, 19.84)];
const CROWN: &[(f32, f32)] = &[(3.0, 19.0), (3.0, 7.5), (7.75, 11.75), (12.0, 4.5), (16.25, 11.75), (21.0, 7.5), (21.0, 19.0)];
const HOUSE: &[(f32, f32)] = &[(12.0, 3.0), (21.5, 11.5), (19.0, 11.5), (19.0, 20.5), (14.0, 20.5), (14.0, 15.5), (10.0, 15.5), (10.0, 20.5), (5.0, 20.5), (5.0, 11.5), (2.5, 11.5)];

/// The clover's circles in the 24 × 24 box: x, y and radius.
const CLOVER: [(f32, f32, f32); 4] = [(12.0, 7.8, 4.4), (16.2, 12.0, 4.4), (12.0, 16.2, 4.4), (7.8, 12.0, 4.4)];

pub const PICTURES: [Picture; 18] = [
    picture("circle", RED, Look::Symbol(ui::Shape::Circle)),
    picture("diamond", YELLOW, Look::Symbol(ui::Shape::Diamond)),
    picture("square", BLUE, Look::Symbol(ui::Shape::Square)),
    picture("triangle", GREEN, Look::Symbol(ui::Shape::Triangle)),
    picture("plus", PURPLE, Look::Symbol(ui::Shape::Plus)),
    picture("star", YELLOW, Look::Outline(STAR)),
    picture("heart", RED, Look::Outline(HEART)),
    picture("moon", BLUE, Look::Outline(MOON)),
    picture("hexagon", PURPLE, Look::Outline(HEXAGON)),
    picture("ring", GREEN, Look::Ring),
    picture("drop", BLUE, Look::Outline(DROP)),
    picture("lightning bolt", YELLOW, Look::Outline(LIGHTNING)),
    picture("cross", RED, Look::Outline(CROSS)),
    picture("clover", GREEN, Look::Clover),
    picture("arrow", PURPLE, Look::Outline(ARROW)),
    picture("leaf", GREEN, Look::Outline(LEAF)),
    picture("crown", YELLOW, Look::Outline(CROWN)),
    picture("house", RED, Look::Outline(HOUSE)),
];

/// The picture for a number, or the first one for a number that has none.
pub fn picture_of(picture: usize) -> &'static Picture {
    PICTURES.get(picture).unwrap_or(&PICTURES[0])
}

/// Such as "red circle".
pub fn name_of(picture: usize) -> String {
    let each = picture_of(picture);
    format!("{} {}", COLOR_NAMES[each.color], each.name)
}

/// The part of a card the picture's 24 × 24 box takes up, as on the web.
const BOX: f32 = 0.68;
/// How far the outline goes out, in the box's units.
const OUTLINE: f32 = 1.25;

/// Draws the picture with its outline into rect, squeezed if rect is narrower than tall.
pub fn draw(painter: &Painter, picture: usize, rect: Rect) {
    if rect.width() < 2.0 {
        return;
    }
    let each = picture_of(picture);
    let (fill, ink) = theme::PIECES[each.color];
    let area = Rect::from_center_size(rect.center(), rect.size() * BOX);
    let unit = area.size() / 24.0;
    let outline = OUTLINE * unit.x.min(unit.y);
    let point = |(x, y): (f32, f32)| pos2(area.left() + x * unit.x, area.top() + y * unit.y);
    // The outline goes under the fill, so only its outer half shows.
    match each.look {
        Look::Symbol(shape) => {
            // The shared symbols fill about half of their square; this one is sized like the web's.
            let side = rect.width() * 0.82;
            let square = Rect::from_center_size(rect.center(), vec2(side, side));
            for step in 0..16 {
                let angle = TAU * step as f32 / 16.0;
                ui::symbol(painter, shape, ink, square.translate(vec2(angle.cos(), angle.sin()) * outline));
            }
            ui::symbol(painter, shape, fill, square);
        }
        Look::Ring => {
            // An ellipse's stroke lies outside it, so the ellipse is the hole.
            let (center, hole, width) = (point((12.0, 12.0)), unit * 4.0, 4.5 * unit.x.min(unit.y));
            painter.add(Shape::ellipse_stroke(center, hole - Vec2::splat(outline), Stroke::new(width + outline * 2.0, ink)));
            painter.add(Shape::ellipse_stroke(center, hole, Stroke::new(width, fill)));
        }
        Look::Clover => {
            for (x, y, r) in CLOVER {
                painter.add(Shape::ellipse_filled(point((x, y)), unit * r + Vec2::splat(outline), ink));
            }
            for (x, y, r) in CLOVER {
                painter.add(Shape::ellipse_filled(point((x, y)), unit * r, fill));
            }
        }
        Look::Outline(outline_points) => {
            let points: Vec<Pos2> = outline_points.iter().map(|&each| point(each)).collect();
            // Thick edges with round corners make the outline.
            for (index, &from) in points.iter().enumerate() {
                let to = points[(index + 1) % points.len()];
                painter.line_segment([from, to], Stroke::new(outline * 2.0, ink));
                painter.circle_filled(from, outline, ink);
            }
            // egui fills only convex shapes, so the inside is cut into triangles.
            let mut mesh = Mesh::default();
            for &each in &points {
                mesh.colored_vertex(each, fill);
            }
            for [a, b, c] in triangles(picture) {
                mesh.add_triangle(*a, *b, *c);
            }
            painter.add(Shape::mesh(mesh));
            // Smooths the edge of the triangles.
            painter.add(Shape::closed_line(points, Stroke::new(1.0, fill)));
        }
    }
}

/// The triangles that make up a picture's outline, worked out once.
fn triangles(picture: usize) -> &'static [[u32; 3]] {
    static ALL: OnceLock<Vec<Vec<[u32; 3]>>> = OnceLock::new();
    let all = ALL.get_or_init(|| {
        PICTURES
            .iter()
            .map(|each| match each.look {
                Look::Outline(points) => cut_into_triangles(&points.iter().map(|&(x, y)| vec2(x, y)).collect::<Vec<_>>()),
                _ => Vec::new(),
            })
            .collect()
    });
    all.get(picture).map_or(&all[0], Vec::as_slice)
}

/// Cuts a polygon into triangles by clipping off one corner after another
/// ("ear clipping"). Works for any polygon whose edges don't cross.
fn cut_into_triangles(points: &[Vec2]) -> Vec<[u32; 3]> {
    let cross = |a: Vec2, b: Vec2, c: Vec2| (b - a).x * (c - b).y - (b - a).y * (c - b).x;
    let area: f32 = (0..points.len()).map(|i| points[i].x * points[(i + 1) % points.len()].y - points[(i + 1) % points.len()].x * points[i].y).sum();
    let turn = area.signum();
    // On an edge counts as inside, so no corner is clipped across another one.
    let inside = |p: Vec2, a: Vec2, b: Vec2, c: Vec2| cross(a, b, p) * turn >= -1e-6 && cross(b, c, p) * turn >= -1e-6 && cross(c, a, p) * turn >= -1e-6;
    let mut left: Vec<usize> = (0..points.len()).collect();
    let mut triangles = Vec::new();
    while left.len() > 3 {
        let count = left.len();
        let ear = (0..count).find(|&k| {
            let (a, b, c) = (left[(k + count - 1) % count], left[k], left[(k + 1) % count]);
            let corner = cross(points[a], points[b], points[c]) * turn;
            corner.abs() < 1e-6
                || (corner > 0.0 && !left.iter().any(|&other| other != a && other != b && other != c && inside(points[other], points[a], points[b], points[c])))
        });
        let Some(k) = ear else { break };
        let (a, b, c) = (left[(k + count - 1) % count], left[k], left[(k + 1) % count]);
        if cross(points[a], points[b], points[c]).abs() >= 1e-6 {
            triangles.push([a as u32, b as u32, c as u32]);
        }
        left.remove(k);
    }
    if left.len() == 3 {
        triangles.push([left[0] as u32, left[1] as u32, left[2] as u32]);
    }
    triangles
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_outline_is_cut_into_triangles_that_cover_it() {
        let twice_area = |a: (f32, f32), b: (f32, f32), c: (f32, f32)| ((b.0 - a.0) * (c.1 - a.1) - (b.1 - a.1) * (c.0 - a.0)).abs();
        for (index, each) in PICTURES.iter().enumerate() {
            if let Look::Outline(points) = each.look {
                let outline = (0..points.len())
                    .map(|i| {
                        let (a, b) = (points[i], points[(i + 1) % points.len()]);
                        a.0 * b.1 - b.0 * a.1
                    })
                    .sum::<f32>()
                    .abs();
                let cut: f32 = triangles(index).iter().map(|&[a, b, c]| twice_area(points[a as usize], points[b as usize], points[c as usize])).sum();
                assert!((outline - cut).abs() < 0.01, "{}: {outline} and {cut}", each.name);
            }
        }
    }
}
