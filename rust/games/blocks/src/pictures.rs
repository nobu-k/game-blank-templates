//! How Falling Blocks looks: the blocks with their marks, the outline where a
//! piece will land, the icons on the buttons, and the icon in the list of games.

use kit::egui::{Color32, Painter, Pos2, Rect, Shape as Mark, Stroke, StrokeKind, pos2, vec2};
use kit::theme;

use crate::model::Shape;

/// The web version's --white, a little softer than pure white.
pub const SOFT_WHITE: Color32 = Color32::from_rgb(242, 245, 247);

/// The well: the board with 2.5% white over it.
pub const WELL: Color32 = Color32::from_rgb(28, 41, 52);

/// The faint lines between the columns: the well with 5% white over it.
pub const WELL_LINE: Color32 = Color32::from_rgb(39, 52, 62);

/// amount of a and the rest of b, like CSS color-mix().
fn mix(a: Color32, b: Color32, amount: f32) -> Color32 {
    let channel = |x: u8, y: u8| (x as f32 * amount + y as f32 * (1.0 - amount)).round() as u8;
    Color32::from_rgb(
        channel(a.r(), b.r()),
        channel(a.g(), b.g()),
        channel(a.b(), b.b()),
    )
}

/// Each shape's color, and a darker ink for its mark.
pub fn colors(shape: Shape) -> (Color32, Color32) {
    match shape {
        Shape::I => (theme::PURPLE, theme::PURPLE_INK),
        Shape::O => (theme::BLUE, theme::BLUE_INK),
        Shape::T => (theme::YELLOW, theme::YELLOW_INK),
        Shape::S => (theme::RED, theme::RED_INK),
        Shape::Z => (theme::GREEN, theme::GREEN_INK),
        Shape::J => (SOFT_WHITE, mix(theme::BOARD, SOFT_WHITE, 0.55)),
        Shape::L => (
            mix(theme::BLUE, theme::GREEN, 0.45),
            mix(theme::BLUE_INK, theme::GREEN_INK, 0.45),
        ),
    }
}

/// CSS saturate(0.25) brightness(0.65), amount of the way: blocks after the end.
fn dull(color: Color32, amount: f32) -> Color32 {
    if amount <= 0.0 {
        return color;
    }
    let (r, g, b) = (color.r() as f32, color.g() as f32, color.b() as f32);
    let s = 0.25;
    let filtered = [
        ((0.213 + 0.787 * s) * r + (0.715 - 0.715 * s) * g + (0.072 - 0.072 * s) * b) * 0.65,
        ((0.213 - 0.213 * s) * r + (0.715 + 0.285 * s) * g + (0.072 - 0.072 * s) * b) * 0.65,
        ((0.213 - 0.213 * s) * r + (0.715 - 0.715 * s) * g + (0.072 + 0.928 * s) * b) * 0.65,
    ];
    let channel =
        |x: f32, y: f32| (x * amount + y * (1.0 - amount)).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(
        channel(filtered[0], r),
        channel(filtered[1], g),
        channel(filtered[2], b),
    )
}

fn brighten(color: Color32, factor: f32) -> Color32 {
    let channel = |x: u8| (x as f32 * factor).round().clamp(0.0, 255.0) as u8;
    Color32::from_rgb(channel(color.r()), channel(color.g()), channel(color.b()))
}

/// How a block is drawn: faded at the end of a game, or lit up and squashed
/// while its row is cleared.
#[derive(Clone, Copy)]
pub struct Look {
    pub dullness: f32,
    pub brightness: f32,
    pub opacity: f32,
}

impl Look {
    pub const PLAIN: Look = Look {
        dullness: 0.0,
        brightness: 1.0,
        opacity: 1.0,
    };

    fn tone(self, color: Color32) -> Color32 {
        brighten(dull(color, self.dullness), self.brightness).gamma_multiply(self.opacity)
    }
}

/// One square of a piece, filling rect, with its shape's mark. cell is the size
/// of a cell of the well, which sets the light and dark edges.
pub fn block(painter: &Painter, rect: Rect, cell: f32, shape: Shape, look: Look) {
    let (fill, ink) = colors(shape);
    let radius = rect.width() * 0.18;
    painter.rect_filled(rect, radius, look.tone(fill));
    // A light edge along the top and a dark one along the bottom.
    let edge = (cell * 0.09).min(rect.height() / 2.0);
    let top = Rect::from_min_max(rect.min, pos2(rect.max.x, rect.min.y + edge));
    let bottom = Rect::from_min_max(pos2(rect.min.x, rect.max.y - edge), rect.max);
    painter.with_clip_rect(top).rect_filled(
        rect,
        radius,
        look.tone(theme::WHITE).gamma_multiply(0.28),
    );
    painter.with_clip_rect(bottom).rect_filled(
        rect,
        radius,
        Color32::from_black_alpha(41).gamma_multiply(look.opacity),
    );
    let side = rect.width().min(rect.height()) * 0.56;
    mark(
        painter,
        shape,
        look.tone(ink),
        Rect::from_center_size(rect.center(), vec2(side, side)),
    );
}

/// The shape's own mark, drawn in a 24 by 24 grid stretched over area.
pub fn mark(painter: &Painter, shape: Shape, color: Color32, area: Rect) {
    let unit = area.width() / 24.0;
    let at = |x: f32, y: f32| area.min + vec2(x, y) * unit;
    let polygon = |points: &[(f32, f32)]| {
        painter.add(Mark::convex_polygon(
            points.iter().map(|&(x, y)| at(x, y)).collect(),
            color,
            Stroke::NONE,
        ));
    };
    match shape {
        // A plus
        Shape::I => {
            polygon(&[(9.6, 5.0), (14.4, 5.0), (14.4, 19.0), (9.6, 19.0)]);
            polygon(&[(5.0, 9.6), (19.0, 9.6), (19.0, 14.4), (5.0, 14.4)]);
        }
        // A square
        Shape::O => polygon(&[(6.5, 6.5), (17.5, 6.5), (17.5, 17.5), (6.5, 17.5)]),
        // A diamond
        Shape::T => polygon(&[(12.0, 4.5), (19.5, 12.0), (12.0, 19.5), (4.5, 12.0)]),
        // A dot
        Shape::S => {
            painter.circle_filled(at(12.0, 12.0), 6.2 * unit, color);
        }
        // A triangle
        Shape::Z => polygon(&[(12.0, 5.0), (19.5, 18.5), (4.5, 18.5)]),
        // A cross, as two bars
        Shape::J => {
            polygon(&[(7.6, 5.2), (18.8, 16.4), (16.4, 18.8), (5.2, 7.6)]);
            polygon(&[(16.4, 5.2), (18.8, 7.6), (7.6, 18.8), (5.2, 16.4)]);
        }
        // A ring
        Shape::L => {
            painter.circle_stroke(at(12.0, 12.0), 5.4 * unit, Stroke::new(3.6 * unit, color));
        }
    }
}

/// The outline that shows where the piece will land.
pub fn ghost(painter: &Painter, rect: Rect, shape: Shape) {
    let (fill, _) = colors(shape);
    painter.rect_stroke(
        rect,
        rect.width() * 0.18,
        Stroke::new(2.0, fill.gamma_multiply(0.5)),
        StrokeKind::Inside,
    );
}

/// A line through points with round ends.
fn stroke(painter: &Painter, points: Vec<Pos2>, width: f32, color: Color32) {
    for end in [points[0], points[points.len() - 1]] {
        painter.circle_filled(end, width / 2.0, color);
    }
    painter.add(Mark::line(points, Stroke::new(width, color)));
}

/// What the buttons of the pad do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Left,
    Rotate,
    Right,
    Down,
    Drop,
}

/// Points on a circle from angle start to end, in degrees, clockwise on the screen.
fn arc(center: (f32, f32), r: f32, start: f32, end: f32) -> Vec<(f32, f32)> {
    (0..=40)
        .map(|i| {
            let angle = (start + (end - start) * i as f32 / 40.0).to_radians();
            (center.0 + r * angle.cos(), center.1 + r * angle.sin())
        })
        .collect()
}

/// A button's icon, in a 24 by 24 grid stretched over area.
pub fn pad_icon(painter: &Painter, action: Action, area: Rect, color: Color32) {
    let lines: Vec<Vec<(f32, f32)>> = match action {
        Action::Left => vec![vec![(14.5, 5.5), (8.0, 12.0), (14.5, 18.5)]],
        Action::Rotate => vec![
            arc((12.0, 12.0), 6.5, 0.0, 313.8),
            vec![(17.0, 3.5), (17.0, 7.7), (12.8, 7.7)],
        ],
        Action::Right => vec![vec![(9.5, 5.5), (16.0, 12.0), (9.5, 18.5)]],
        Action::Down => vec![vec![(5.5, 9.5), (12.0, 16.0), (18.5, 9.5)]],
        Action::Drop => vec![
            vec![(6.0, 5.5), (12.0, 11.5), (18.0, 5.5)],
            vec![(6.0, 11.5), (12.0, 17.5), (18.0, 11.5)],
            vec![(5.0, 20.5), (19.0, 20.5)],
        ],
    };
    let unit = area.width() / 24.0;
    for line in lines {
        stroke(
            painter,
            line.into_iter()
                .map(|(x, y)| area.min + vec2(x, y) * unit)
                .collect(),
            2.5 * unit,
            color,
        );
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    Left,
    Right,
    Up,
    Down,
}

/// An arrow like ← for the list of keys, in a square: not every font has arrows.
pub fn arrow(painter: &Painter, direction: Arrow, area: Rect, color: Color32) {
    let unit = area.width() / 12.0;
    // Pointing left; turned for the other directions.
    let turn = |(x, y): (f32, f32)| match direction {
        Arrow::Left => (x, y),
        Arrow::Right => (12.0 - x, y),
        Arrow::Up => (y, x),
        Arrow::Down => (y, 12.0 - x),
    };
    for line in [
        vec![(1.5, 6.0), (10.5, 6.0)],
        vec![(5.0, 2.5), (1.5, 6.0), (5.0, 9.5)],
    ] {
        let points = line.into_iter().map(|point| {
            let (x, y) = turn(point);
            area.min + vec2(x, y) * unit
        });
        stroke(painter, points.collect(), 1.3 * unit, color);
    }
}

/// The icon: a piece on its way down to a pile with a gap it fits in, as
/// column, row and color, in a well five blocks wide.
const ICON_BLOCKS: [(f32, f32, Color32); 11] = [
    (1.0, 0.0, theme::YELLOW),
    (2.0, 0.0, theme::YELLOW),
    (3.0, 0.0, theme::YELLOW),
    (2.0, 1.0, theme::YELLOW),
    (0.0, 3.0, theme::RED),
    (0.0, 4.0, theme::RED),
    (1.0, 4.0, theme::BLUE),
    (3.0, 4.0, theme::GREEN),
    (4.0, 2.0, theme::PURPLE),
    (4.0, 3.0, theme::PURPLE),
    (4.0, 4.0, theme::PURPLE),
];

/// The web version's icon, in a 64 by 64 box.
pub fn icon(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect, 12.0, theme::BOARD);
    let unit = rect.width() / 64.0;
    for (col, row, color) in ICON_BLOCKS {
        let min = rect.min + vec2(5.0 + col * 11.0, 5.0 + row * 11.0) * unit;
        painter.rect_filled(
            Rect::from_min_size(min, vec2(10.0, 10.0) * unit),
            2.0 * unit,
            color,
        );
    }
}
