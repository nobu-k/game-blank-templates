//! Ships, shots and cursors, in the web version's units: 10 to a square of the grid.

use kit::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use kit::{theme, ui};

pub const LABEL: Color32 = Color32::from_rgb(127, 151, 170);
pub const SPLASH: Color32 = Color32::from_rgb(169, 188, 203);
/// The web version's --white, a little softer than pure white.
pub const HULL: Color32 = Color32::from_rgb(242, 245, 247);
/// Over the enemy's grid until the battle starts.
pub const SHADE: Color32 = Color32::from_rgba_premultiplied(16, 26, 34, 184);

/// Points along a quadratic curve, without its start.
pub fn quad(start: Pos2, control: Pos2, end: Pos2, steps: usize) -> Vec<Pos2> {
    (1..=steps)
        .map(|index| {
            let t = index as f32 / steps as f32;
            let (a, b, c) = ((1.0 - t) * (1.0 - t), 2.0 * (1.0 - t) * t, t * t);
            pos2(a * start.x + b * control.x + c * end.x, a * start.y + b * control.y + c * end.y)
        })
        .collect()
}

/// The outline of a ship over the squares from (left, top) up to but not
/// including (right, bottom), in units: its bow at the right or bottom end.
/// Clockwise on the screen, as egui likes its shapes.
pub fn hull_outline(left: f32, top: f32, right: f32, bottom: f32) -> Vec<Pos2> {
    let across = right - left >= bottom - top;
    let (u0, u1) = if across { (left, right) } else { (top, bottom) };
    let (v0, v1) = if across { (top, bottom) } else { (left, right) };
    let (a, b) = (u0 * 10.0 + 1.2, u1 * 10.0 - 1.2);
    let mid = (v0 + v1) / 2.0 * 10.0;
    let half = (v1 - v0) * 10.0 * 0.34;
    let point = |u: f32, v: f32| if across { pos2(u, v) } else { pos2(v, u) };
    let mut points = vec![point(a + 1.8, mid - half), point(b - 4.5, mid - half)];
    points.extend(quad(point(b - 4.5, mid - half), point(b - 1.2, mid - half), point(b, mid), 8));
    points.extend(quad(point(b, mid), point(b - 1.2, mid + half), point(b - 4.5, mid + half), 8));
    points.push(point(a + 1.8, mid + half));
    points.extend(quad(point(a + 1.8, mid + half), point(a, mid + half), point(a, mid + half - 1.8), 4));
    points.push(point(a, mid - half + 1.8));
    points.extend(quad(point(a, mid - half + 1.8), point(a, mid - half), point(a + 1.8, mid - half), 4));
    points.pop();
    let area: f32 = points.iter().zip(points.iter().cycle().skip(1)).map(|(p, q)| p.x * q.y - q.x * p.y).sum();
    if area < 0.0 {
        points.reverse();
    }
    points
}

/// A line with round ends.
pub fn line(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    painter.circle_filled(from, width / 2.0, color);
    painter.circle_filled(to, width / 2.0, color);
}

/// An x: two lines from size away from center in each corner direction.
pub fn cross(painter: &Painter, center: Pos2, size: f32, width: f32, color: Color32) {
    line(painter, center - vec2(size, size), center + vec2(size, size), width, color);
    line(painter, center + vec2(-size, size), center + vec2(size, -size), width, color);
}

/// Cross hairs: a ring, and four ticks from inner to outer away from center.
pub fn aim(painter: &Painter, center: Pos2, radius: f32, outer: f32, inner: f32, width: f32, opacity: f32) {
    let color = theme::YELLOW.gamma_multiply(opacity);
    painter.circle_stroke(center, radius, Stroke::new(width, color));
    for direction in [vec2(0.0, -1.0), vec2(0.0, 1.0), vec2(-1.0, 0.0), vec2(1.0, 0.0)] {
        line(painter, center + direction * outer, center + direction * inner, width, color);
    }
}

/// How a ship on a grid is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Look {
    Afloat,
    Sunk,
    /// The computer's ships that were still afloat when you lost.
    Revealed,
    /// The ship you are placing, where it can go.
    Ghost,
    /// The ship you are placing, where it can't go.
    Blocked,
}

impl Look {
    /// The color of the dots along the ship, if it has them.
    pub fn turret(self) -> Option<Color32> {
        match self {
            Look::Afloat | Look::Revealed => Some(LABEL),
            Look::Ghost => Some(theme::GREEN_INK),
            Look::Sunk | Look::Blocked => None,
        }
    }
}

/// Draws a hull through points on the screen; unit is the size of a unit.
pub fn hull(painter: &Painter, points: Vec<Pos2>, look: Look, unit: f32) {
    let fill = match look {
        Look::Afloat => Some(HULL),
        Look::Sunk => Some(theme::RED_INK),
        Look::Revealed => None,
        Look::Ghost => Some(theme::GREEN.gamma_multiply(0.85)),
        Look::Blocked => Some(theme::RED.gamma_multiply(0.22)),
    };
    if let Some(fill) = fill {
        painter.add(Shape::convex_polygon(points.clone(), fill, Stroke::NONE));
    }
    match look {
        Look::Sunk => {
            painter.add(Shape::closed_line(points, Stroke::new(0.6 * unit, theme::RED)));
        }
        Look::Revealed => ui::dashed_line(painter, &points, true, Stroke::new(0.7 * unit, HULL), 2.0 * unit, 1.2 * unit),
        Look::Blocked => ui::dashed_line(painter, &points, true, Stroke::new(0.8 * unit, theme::RED), 1.6 * unit, 1.2 * unit),
        Look::Afloat | Look::Ghost => {}
    }
}

/// How a ship in the list beside a grid is drawn.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Placed,
    /// The one to place now.
    Next,
    /// Still to place.
    Waiting,
    Afloat,
    Sunk,
}

/// A ship of the list beside a grid, length squares long, with its left end
/// at left and height points tall around middle. Returns its width.
pub fn roster_ship(painter: &Painter, left: f32, middle: f32, length: i32, status: Status, height: f32) -> f32 {
    let unit = height / 10.0;
    let origin = pos2(left, middle - height / 2.0);
    let points: Vec<Pos2> = hull_outline(0.0, 0.0, length as f32, 1.0).into_iter().map(|point| origin + point.to_vec2() * unit).collect();
    let sunk = theme::mix(theme::PAGE, theme::RED, 0.55);
    let (fill, edge, width) = match status {
        Status::Placed | Status::Afloat => (Some(theme::TEXT), theme::TEXT, 1.4),
        Status::Waiting => (None, theme::MUTED, 1.4),
        Status::Next => (None, theme::ACCENT, 2.0),
        Status::Sunk => (Some(sunk), sunk, 1.4),
    };
    if let Some(fill) = fill {
        painter.add(Shape::convex_polygon(points.clone(), fill, Stroke::NONE));
    }
    if status == Status::Next {
        ui::dashed_line(painter, &points, true, Stroke::new(width * unit, edge), 3.0 * unit, 2.0 * unit);
    } else {
        painter.add(Shape::closed_line(points, Stroke::new(width * unit, edge)));
    }
    if status == Status::Sunk {
        line(painter, origin + vec2(3.0, 8.5) * unit, origin + vec2(length as f32 * 10.0 - 3.0, 1.5) * unit, 1.6 * unit, theme::TEXT);
    }
    length as f32 * 10.0 * unit
}

/// The outline of a rounded rectangle, as points for a dashed line.
pub fn rounded_rect(rect: Rect, radius: f32) -> Vec<Pos2> {
    let corners = [
        (pos2(rect.right() - radius, rect.top() + radius), -90.0_f32),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 90.0),
        (pos2(rect.left() + radius, rect.top() + radius), 180.0),
    ];
    corners
        .iter()
        .flat_map(|&(center, start)| {
            (0..7).map(move |step| {
                let angle = (start + step as f32 * 15.0).to_radians();
                center + vec2(angle.cos(), angle.sin()) * radius
            })
        })
        .collect()
}
