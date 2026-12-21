//! The bunch of balloons beside the word, drawn the way the web version's
//! picture is: in its units, 168 wide and 216 tall, scaled to fit.

use std::f32::consts::PI;

use kit::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, pos2, vec2};
use kit::theme;

/// The part of the picture's units that is drawn: its top-left corner and its size.
const VIEW_MIN: Pos2 = pos2(16.0, 4.0);
pub const VIEW_WIDTH: f32 = 168.0;
pub const VIEW_HEIGHT: f32 = 216.0;
/// Where the strings meet.
const KNOT: Pos2 = pos2(100.0, 176.0);
/// Half the width and half the height of a balloon.
const RX: f32 = 20.0;
const RY: f32 = 24.0;

pub struct Balloon {
    pub x: f32,
    pub y: f32,
    pub color: Color32,
    /// After how many wrong letters it pops.
    pub pops_at: i32,
}

/// Where each balloon floats, its color, and after how many wrong letters it
/// pops. The back row comes first, so the front row is drawn over it.
pub const BALLOONS: [Balloon; 7] = [
    Balloon { x: 64.0, y: 52.0, color: theme::RED, pops_at: 5 },
    Balloon { x: 100.0, y: 40.0, color: theme::YELLOW, pops_at: 7 },
    Balloon { x: 136.0, y: 52.0, color: theme::BLUE, pops_at: 3 },
    Balloon { x: 44.0, y: 94.0, color: theme::PURPLE, pops_at: 1 },
    Balloon { x: 82.0, y: 90.0, color: theme::GREEN, pops_at: 6 },
    Balloon { x: 118.0, y: 90.0, color: theme::RED, pops_at: 4 },
    Balloon { x: 156.0, y: 94.0, color: theme::YELLOW, pops_at: 2 },
];

// How long things take, in seconds.
pub const POP_SECONDS: f32 = 0.22;
pub const SPARK_SECONDS: f32 = 0.45;
const STRING_FADE_SECONDS: f32 = 0.3;
const SWAY_SECONDS: f32 = 3.5;
const RISE_SECONDS: f32 = 0.7;

/// Points along a cubic Bézier curve, without the first one.
fn cubic(p0: Pos2, p1: Pos2, p2: Pos2, p3: Pos2) -> Vec<Pos2> {
    (1..=16)
        .map(|index| {
            let t = index as f32 / 16.0;
            let u = 1.0 - t;
            let weights = [u * u * u, 3.0 * u * u * t, 3.0 * u * t * t, t * t * t];
            pos2(
                weights[0] * p0.x + weights[1] * p1.x + weights[2] * p2.x + weights[3] * p3.x,
                weights[0] * p0.y + weights[1] * p1.y + weights[2] * p2.y + weights[3] * p3.y,
            )
        })
        .collect()
}

/// Points along a quadratic Bézier curve, the first one included.
pub fn quadratic(p0: Pos2, p1: Pos2, p2: Pos2) -> Vec<Pos2> {
    (0..=16)
        .map(|index| {
            let t = index as f32 / 16.0;
            let u = 1.0 - t;
            pos2(u * u * p0.x + 2.0 * u * t * p1.x + t * t * p2.x, u * u * p0.y + 2.0 * u * t * p1.y + t * t * p2.y)
        })
        .collect()
}

/// A balloon around (x, y): round on top, a little narrower at the bottom.
fn body(x: f32, y: f32) -> Vec<Pos2> {
    let top = pos2(x, y - RY);
    let bottom = pos2(x, y + RY);
    let mut points = vec![top];
    points.extend(cubic(top, pos2(x + RX * 1.6, y - RY), pos2(x + RX * 1.05, y + RY * 0.75), bottom));
    let mut back = cubic(bottom, pos2(x - RX * 1.05, y + RY * 0.75), pos2(x - RX * 1.6, y - RY), top);
    back.pop();
    points.extend(back);
    points
}

/// The little triangle under a balloon.
fn knot(x: f32, y: f32) -> Vec<Pos2> {
    vec![pos2(x - 4.0, y + RY + 5.0), pos2(x, y + RY - 1.0), pos2(x + 4.0, y + RY + 5.0)]
}

/// The light on a balloon: an ellipse, turned by 25 degrees.
fn shine(x: f32, y: f32) -> Vec<Pos2> {
    let center = pos2(x - 8.0, y - 9.0);
    let (sin, cos) = 25f32.to_radians().sin_cos();
    (0..24)
        .map(|index| {
            let angle = index as f32 / 24.0 * 2.0 * PI;
            let (px, py) = (4.0 * angle.cos(), 7.5 * angle.sin());
            pos2(center.x + px * cos - py * sin, center.y + px * sin + py * cos)
        })
        .collect()
}

fn string(x: f32, y: f32) -> Vec<Pos2> {
    let top = y + RY + 4.0;
    quadratic(pos2(x, top), pos2(x + (KNOT.x - x) * 0.15, (top + KNOT.y) / 2.0 + 8.0), KNOT)
}

/// The bow where the strings meet: two loops.
fn bow() -> [Vec<Pos2>; 2] {
    let loop_to = |side: f32| {
        let end = pos2(100.0 + 15.0 * side, 176.0);
        let mut points = vec![KNOT];
        points.extend(cubic(KNOT, pos2(100.0 + 6.0 * side, 167.0), pos2(100.0 + 17.0 * side, 168.0), end));
        points.extend(cubic(end, pos2(100.0 + 13.0 * side, 184.0), pos2(100.0 + 6.0 * side, 180.0), KNOT));
        points.pop();
        points
    };
    [loop_to(-1.0), loop_to(1.0)]
}

/// From 0 to 1 and back, every 2 * seconds, easing in and out at both ends.
fn swing(clock: f32, seconds: f32) -> f32 {
    let phase = (clock / seconds) % 2.0;
    theme::ease_in_out(if phase <= 1.0 { phase } else { 2.0 - phase })
}

/// How big a popping balloon is, and how much of it shows.
fn pop(age: f32) -> (f32, f32) {
    let t = age / POP_SECONDS;
    if t < 0.6 {
        return (1.0 + 0.25 * theme::ease_in(t / 0.6), 1.0);
    }
    let done = theme::ease_in((t - 0.6) / 0.4);
    (1.25 + 0.15 * done, 1.0 - done)
}

/// Turns the picture's units into points on the screen, after turning the
/// bunch around the knot and lifting it.
struct Pen {
    origin: Pos2,
    scale: f32,
    sin: f32,
    cos: f32,
    lift: f32,
}

impl Pen {
    fn at(&self, point: Pos2) -> Pos2 {
        let (dx, dy) = (point.x - KNOT.x, point.y - KNOT.y);
        let x = KNOT.x + dx * self.cos - dy * self.sin;
        let y = KNOT.y + dx * self.sin + dy * self.cos - self.lift;
        self.origin + vec2(x - VIEW_MIN.x, y - VIEW_MIN.y) * self.scale
    }

    /// The points, grown by grow around center first.
    fn all(&self, points: &[Pos2], center: Pos2, grow: f32) -> Vec<Pos2> {
        points.iter().map(|point| self.at(center + (*point - center) * grow)).collect()
    }
}

fn line(painter: &Painter, points: Vec<Pos2>, width: f32, color: Color32) {
    for end in [points[0], points[points.len() - 1]] {
        painter.circle_filled(end, width / 2.0, color);
    }
    painter.add(Shape::line(points, Stroke::new(width, color)));
}

fn draw_balloon(painter: &Painter, pen: &Pen, balloon: &Balloon, grow: f32, alpha: f32) {
    let center = pos2(balloon.x, balloon.y);
    let fill = balloon.color.gamma_multiply(alpha);
    let edge = Stroke::new(pen.scale * grow, Color32::from_black_alpha(51).gamma_multiply(alpha));
    painter.add(Shape::convex_polygon(pen.all(&knot(balloon.x, balloon.y), center, grow), fill, edge));
    painter.add(Shape::convex_polygon(pen.all(&body(balloon.x, balloon.y), center, grow), fill, edge));
    let shine_color = Color32::from_white_alpha(115).gamma_multiply(alpha);
    painter.add(Shape::convex_polygon(pen.all(&shine(balloon.x, balloon.y), center, grow), shine_color, Stroke::NONE));
}

/// The size of the picture when it fits into size.
pub fn fitted_scale(rect: Rect) -> f32 {
    (rect.width() / VIEW_WIDTH).min(rect.height() / VIEW_HEIGHT)
}

/// Draws the balloons in the middle of rect. misses is how many wrong letters
/// there were, and popped_age(index) says how long ago each popped balloon popped.
pub fn draw_bunch(painter: &Painter, rect: Rect, misses: i32, won: bool, clock: f32, popped_age: impl Fn(usize) -> f32) {
    let scale = fitted_scale(rect);
    if scale <= 0.0 {
        return;
    }
    let size = vec2(VIEW_WIDTH, VIEW_HEIGHT) * scale;
    let angle = (-2.0 + 4.0 * swing(clock, SWAY_SECONDS)).to_radians();
    let lift = if won { 8.0 * swing(clock, RISE_SECONDS) } else { 0.0 };
    let pen = Pen { origin: rect.center() - size / 2.0, scale, sin: angle.sin(), cos: angle.cos(), lift };
    // How long ago each balloon popped, or None if it hasn't.
    let age = |index: usize| (misses >= BALLOONS[index].pops_at).then(|| popped_age(index));

    for (index, balloon) in BALLOONS.iter().enumerate() {
        let shown = age(index).map_or(1.0, |age| 1.0 - theme::ease_out(age / STRING_FADE_SECONDS));
        if shown > 0.0 {
            let points = string(balloon.x, balloon.y).into_iter().map(|point| pen.at(point)).collect();
            line(painter, points, 1.25 * scale, Color32::from_white_alpha(140).gamma_multiply(shown));
        }
    }
    let ribbons = [quadratic(KNOT, pos2(91.0, 192.0), pos2(96.0, 214.0)), quadratic(KNOT, pos2(108.0, 190.0), pos2(107.0, 210.0))];
    for ribbon in ribbons {
        line(painter, ribbon.into_iter().map(|point| pen.at(point)).collect(), 2.0 * scale, theme::WHITE);
    }
    for bow_loop in bow() {
        painter.add(Shape::convex_polygon(bow_loop.into_iter().map(|point| pen.at(point)).collect(), theme::WHITE, Stroke::NONE));
    }

    for (index, balloon) in BALLOONS.iter().enumerate() {
        let Some(age) = age(index) else {
            draw_balloon(painter, &pen, balloon, 1.0, 1.0);
            continue;
        };
        if age < POP_SECONDS {
            let (grow, alpha) = pop(age);
            draw_balloon(painter, &pen, balloon, grow, alpha);
        }
        if age < SPARK_SECONDS {
            let t = theme::ease_out(age / SPARK_SECONDS);
            let grow = 0.6 + 0.7 * t;
            let center = pos2(balloon.x, balloon.y);
            let color = balloon.color.gamma_multiply(1.0 - t);
            for spark in 0..8 {
                let angle = spark as f32 * PI / 4.0 + PI / 8.0;
                let direction = vec2(angle.cos(), angle.sin());
                let points = pen.all(&[center + direction * 16.0, center + direction * 27.0], center, grow);
                line(painter, points, 3.0 * scale, color);
            }
        }
    }
}
