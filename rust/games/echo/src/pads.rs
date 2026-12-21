//! How each pad looks, from pad 0 at the top left to pad 3.

use kit::egui::Color32;
use kit::theme;

/// The symbol on a pad.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Symbol {
    Circle,
    Triangle,
    Diamond,
    Star,
}

/// Which way the arrow key that presses a pad points.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    Up,
    Right,
    Left,
    Down,
}

pub struct PadLook {
    /// As the game names it, such as "red circle".
    pub name: &'static str,
    /// The pad, and a darker ink for its symbol when lit.
    pub color: Color32,
    pub ink: Color32,
    pub symbol: Symbol,
    pub arrow: Arrow,
}

pub const PADS: [PadLook; 4] = [
    PadLook { name: "red circle", color: theme::RED, ink: theme::RED_INK, symbol: Symbol::Circle, arrow: Arrow::Up },
    PadLook { name: "blue triangle", color: theme::BLUE, ink: theme::BLUE_INK, symbol: Symbol::Triangle, arrow: Arrow::Right },
    PadLook { name: "yellow diamond", color: theme::YELLOW, ink: theme::YELLOW_INK, symbol: Symbol::Diamond, arrow: Arrow::Left },
    PadLook { name: "purple star", color: theme::PURPLE, ink: theme::PURPLE_INK, symbol: Symbol::Star, arrow: Arrow::Down },
];

/// The corners of the triangle, the diamond and the star, in a 24 by 24 box.
pub const TRIANGLE: [(f32, f32); 3] = [(12.0, 4.8), (19.6, 18.0), (4.4, 18.0)];
pub const DIAMOND: [(f32, f32); 4] = [(12.0, 4.2), (19.4, 12.0), (12.0, 19.8), (4.6, 12.0)];
pub const STAR: [(f32, f32); 10] = [
    (12.0, 4.6),
    (14.0, 9.85),
    (19.61, 10.13),
    (15.23, 13.65),
    (16.7, 19.07),
    (12.0, 16.0),
    (7.3, 19.07),
    (8.77, 13.65),
    (4.39, 10.13),
    (10.0, 9.85),
];
/// The circle's radius, around the middle of the box.
pub const CIRCLE_RADIUS: f32 = 6.6;

/// The name of a pad, even one that doesn't exist.
pub fn pad_name(pad: Option<usize>) -> String {
    match pad {
        Some(pad) if pad < PADS.len() => PADS[pad].name.to_owned(),
        Some(pad) => format!("pad {pad}"),
        None => "no pad".to_owned(),
    }
}
