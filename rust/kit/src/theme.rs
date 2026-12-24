//! The colors every game uses, the same as in the web and Python versions.

use std::f32::consts::PI;

use eframe::egui::Color32;

pub const PAGE: Color32 = Color32::from_rgb(230, 237, 241);
pub const TEXT: Color32 = Color32::from_rgb(22, 36, 47);
pub const MUTED: Color32 = Color32::from_rgb(82, 101, 116);
pub const CONTROL: Color32 = Color32::from_rgb(255, 255, 255);
pub const CONTROL_EDGE: Color32 = Color32::from_rgb(188, 202, 212);
pub const BOARD: Color32 = Color32::from_rgb(22, 36, 47);
pub const BOARD_LINE: Color32 = Color32::from_rgb(36, 56, 74);
pub const ACCENT: Color32 = Color32::from_rgb(29, 98, 201);
pub const ON_ACCENT: Color32 = Color32::from_rgb(255, 255, 255);
pub const NOTE: Color32 = Color32::from_rgb(251, 227, 162);
pub const NOTE_TEXT: Color32 = Color32::from_rgb(61, 42, 0);
pub const PASS: Color32 = Color32::from_rgb(26, 122, 72);
pub const FAIL: Color32 = Color32::from_rgb(179, 38, 30);
pub const WHITE: Color32 = Color32::from_rgb(255, 255, 255);

// Good, warning and bad news in learning mode: what the last save changed,
// and the answers in the quizzes. The same as the web's --good, --warn and --bad.
pub const GOOD: Color32 = Color32::from_rgb(26, 122, 72);
pub const GOOD_TEXT: Color32 = Color32::from_rgb(15, 90, 54);
pub const GOOD_BACK: Color32 = Color32::from_rgb(220, 245, 230);
pub const WARN_TEXT: Color32 = Color32::from_rgb(122, 67, 0);
pub const WARN_BACK: Color32 = Color32::from_rgb(255, 240, 217);
pub const BAD: Color32 = Color32::from_rgb(196, 51, 42);
pub const BAD_TEXT: Color32 = Color32::from_rgb(156, 34, 27);
pub const BAD_BACK: Color32 = Color32::from_rgb(253, 227, 225);
/// A check that fails, in the bar of checks.
pub const BAD_LIGHT: Color32 = Color32::from_rgb(240, 198, 194);
/// The dark veil behind a window over everything.
pub const BACKDROP: Color32 = Color32::from_rgba_premultiplied(3, 7, 10, 140);

pub const RED: Color32 = Color32::from_rgb(238, 90, 82);
pub const RED_INK: Color32 = Color32::from_rgb(163, 35, 31);
pub const YELLOW: Color32 = Color32::from_rgb(244, 193, 61);
pub const YELLOW_INK: Color32 = Color32::from_rgb(168, 116, 0);
pub const BLUE: Color32 = Color32::from_rgb(63, 142, 240);
pub const BLUE_INK: Color32 = Color32::from_rgb(17, 74, 150);
pub const GREEN: Color32 = Color32::from_rgb(61, 174, 116);
pub const GREEN_INK: Color32 = Color32::from_rgb(15, 90, 54);
pub const PURPLE: Color32 = Color32::from_rgb(177, 132, 238);
pub const PURPLE_INK: Color32 = Color32::from_rgb(95, 47, 166);

/// Piece colors, each with a darker ink for the symbol drawn on it.
pub const PIECES: [(Color32, Color32); 5] = [
    (RED, RED_INK),
    (YELLOW, YELLOW_INK),
    (BLUE, BLUE_INK),
    (GREEN, GREEN_INK),
    (PURPLE, PURPLE_INK),
];

/// The web's white, a sixth piece color, and the gray of the star drawn on it.
pub const WHITE_PIECE: Color32 = Color32::from_rgb(242, 245, 247);
pub const WHITE_PIECE_INK: Color32 = Color32::from_rgb(101, 112, 121);

/// PIECES and white, for a game with six colors. ui::SHAPES_SIX has their symbols.
pub const PIECES_SIX: [(Color32, Color32); 6] = [
    (RED, RED_INK),
    (YELLOW, YELLOW_INK),
    (BLUE, BLUE_INK),
    (GREEN, GREEN_INK),
    (PURPLE, PURPLE_INK),
    (WHITE_PIECE, WHITE_PIECE_INK),
];

/// The color t of the way from a to b, t from 0 to 1: mix(a, b, 0.3) looks like
/// b drawn at 30% over a.
pub fn mix(a: Color32, b: Color32, t: f32) -> Color32 {
    let t = t.clamp(0.0, 1.0);
    let channel = |x: u8, y: u8| (f32::from(x) + (f32::from(y) - f32::from(x)) * t).round() as u8;
    Color32::from_rgb(channel(a.r(), b.r()), channel(a.g(), b.g()), channel(a.b(), b.b()))
}

// Easing for animations: each takes how far along it is, from 0 to 1 (clamped),
// and gives how far the thing has moved, also from 0 to 1.

/// Starts fast and slows down: 1 - (1 - t)².
pub fn ease_out(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t) * (1.0 - t)
}

/// Like ease_out, slowing down more at the end: 1 - (1 - t)³.
pub fn ease_out_cubic(t: f32) -> f32 {
    1.0 - (1.0 - t.clamp(0.0, 1.0)).powi(3)
}

/// Starts slowly and speeds up: t².
pub fn ease_in(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    t * t
}

/// Slow at both ends: half a cosine wave.
pub fn ease_in_out(t: f32) -> f32 {
    (1.0 - (PI * t.clamp(0.0, 1.0)).cos()) / 2.0
}

/// `value` moved toward `target` by at most `step`, for fading something in or out.
pub fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target { (value + step).min(target) } else { (value - step).max(target) }
}
