//! How each color looks, and its name on the screen.

use kit::egui::Color32;
use kit::theme;
use kit::ui::{self, Shape};

pub const NAMES: [&str; 6] = ["red", "yellow", "blue", "green", "purple", "white"];

/// Each color also has its own mark, so color is never the only cue.
pub const SHAPES: [Shape; 6] = ui::SHAPES_SIX;

/// A color's fill and the ink of its mark: the kit's six piece colors, the
/// last the web version's white. A number that isn't a color is a blank
/// square, its ink the same as its fill.
pub fn fill_of(color: u8) -> (Color32, Color32) {
    theme::PIECES_SIX.get(color as usize).copied().unwrap_or((theme::BOARD_LINE, theme::BOARD_LINE))
}

pub fn shape_of(color: u8) -> Option<Shape> {
    SHAPES.get(color as usize).copied()
}

pub fn color_name(color: u8) -> String {
    NAMES.get(color as usize).map_or_else(|| format!("color {color}"), |name| (*name).to_owned())
}

/// Such as "Blue", to start a sentence with.
pub fn capital_name(color: u8) -> String {
    let name = color_name(color);
    let mut letters = name.chars();
    letters.next().map_or_else(String::new, |first| first.to_uppercase().chain(letters).collect())
}
