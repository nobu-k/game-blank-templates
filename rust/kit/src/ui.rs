//! Drawing helpers shared by the games: fonts, text, buttons, panels and symbols.

use std::f32::consts::{FRAC_PI_2, PI, TAU};
use std::sync::Arc;

use eframe::egui::epaint::Tessellator;
use eframe::egui::text::{LayoutJob, TextFormat};
use eframe::egui::{
    self, Align2, Atom, Color32, FontData, FontDefinitions, FontFamily, FontId, Id, Mesh, Painter, Pos2, Rect, Response,
    RichText, Sense, Stroke, StrokeKind, Ui, Vec2, pos2, vec2,
};

use crate::theme;

pub fn regular(size: f32) -> FontId {
    FontId::new(size, FontFamily::Proportional)
}

pub fn bold(size: f32) -> FontId {
    FontId::new(size, FontFamily::Name("bold".into()))
}

pub fn mono(size: f32) -> FontId {
    FontId::new(size, FontFamily::Monospace)
}

// Nicer fonts if the computer has them; egui's own fonts otherwise.
const SANS: &[&str] = &[
    "/usr/share/fonts/truetype/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/google-noto/NotoSans-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans.ttf",
    "/usr/share/fonts/TTF/DejaVuSans.ttf",
    "C:\\Windows\\Fonts\\segoeui.ttf",
    "/System/Library/Fonts/Supplemental/Arial.ttf",
    "/Library/Fonts/Arial.ttf",
];
const SANS_BOLD: &[&str] = &[
    "/usr/share/fonts/truetype/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/google-noto/NotoSans-Bold.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSans-Bold.ttf",
    "/usr/share/fonts/TTF/DejaVuSans-Bold.ttf",
    "C:\\Windows\\Fonts\\segoeuib.ttf",
    "/System/Library/Fonts/Supplemental/Arial Bold.ttf",
    "/Library/Fonts/Arial Bold.ttf",
];
const MONO: &[&str] = &[
    "/usr/share/fonts/truetype/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/noto/NotoSansMono-Regular.ttf",
    "/usr/share/fonts/truetype/dejavu/DejaVuSansMono.ttf",
    "/usr/share/fonts/TTF/DejaVuSansMono.ttf",
    "C:\\Windows\\Fonts\\consola.ttf",
];

fn add_font(fonts: &mut FontDefinitions, name: &str, paths: &[&str], family: FontFamily) {
    if let Some(bytes) = paths.iter().find_map(|path| std::fs::read(path).ok()) {
        fonts.font_data.insert(name.to_owned(), Arc::new(FontData::from_owned(bytes)));
        fonts.families.entry(family).or_default().insert(0, name.to_owned());
    }
}

/// Fonts, colors and spacing for every window.
pub fn setup(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    add_font(&mut fonts, "sans", SANS, FontFamily::Proportional);
    add_font(&mut fonts, "mono", MONO, FontFamily::Monospace);
    let regular = fonts.families[&FontFamily::Proportional].clone();
    fonts.families.insert(FontFamily::Name("bold".into()), regular);
    add_font(&mut fonts, "sans-bold", SANS_BOLD, FontFamily::Name("bold".into()));
    ctx.set_fonts(fonts);

    ctx.set_visuals(egui::Visuals::light());
    ctx.style_mut(|style| {
        let visuals = &mut style.visuals;
        visuals.panel_fill = theme::PAGE;
        visuals.window_fill = theme::CONTROL;
        visuals.selection.bg_fill = theme::ACCENT;
        visuals.selection.stroke = Stroke::new(1.0, theme::ON_ACCENT);
        for (state, edge) in [
            (&mut visuals.widgets.inactive, theme::CONTROL_EDGE),
            (&mut visuals.widgets.hovered, theme::ACCENT),
            (&mut visuals.widgets.active, theme::ACCENT),
        ] {
            state.weak_bg_fill = theme::CONTROL;
            state.bg_fill = theme::CONTROL;
            state.bg_stroke = Stroke::new(1.0, edge);
            state.fg_stroke = Stroke::new(1.0, theme::TEXT);
            state.corner_radius = 10.into();
            state.expansion = 0.0;
        }
        visuals.widgets.active.weak_bg_fill = theme::PAGE;
        visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0, theme::TEXT);
        style.spacing.button_padding = vec2(16.0, 8.0);
        style.spacing.item_spacing = vec2(8.0, 8.0);
        style.interaction.selectable_labels = false;
    });
}

/// 12345 as "12,345".
pub fn thousands(number: impl Into<i64>) -> String {
    let number = number.into();
    let digits = number.unsigned_abs().to_string();
    let mut out = String::new();
    for (index, digit) in digits.chars().enumerate() {
        if index > 0 && (digits.len() - index) % 3 == 0 {
            out.push(',');
        }
        out.push(digit);
    }
    if number < 0 { format!("-{out}") } else { out }
}

/// "1 tile", "2 tiles".
pub fn count(amount: usize, noun: &str) -> String {
    count_as(amount, noun, &format!("{noun}s"))
}

/// "1 press", "2 presses": for words that don't just add an s.
pub fn count_as(amount: usize, one: &str, many: &str) -> String {
    format!("{amount} {}", if amount == 1 { one } else { many })
}

/// How wide a piece of text is.
pub fn text_width(ui: &Ui, text: &str, font: FontId) -> f32 {
    ui.painter().layout_no_wrap(text.to_owned(), font, Color32::WHITE).size().x
}

/// Text in which **stars** mark bold parts and `backticks` mark code, as one
/// paragraph for a Label, which wraps it.
pub fn rich(text: &str, size: f32, color: Color32) -> LayoutJob {
    let mut job = LayoutJob::default();
    let mut is_bold = false;
    for (index, part) in text.split('`').enumerate() {
        if index % 2 == 1 {
            job.append(part, 0.0, TextFormat { font_id: mono(size - 1.0), color, ..TextFormat::default() });
            continue;
        }
        for (count, piece) in part.split("**").enumerate() {
            if count > 0 {
                is_bold = !is_bold;
            }
            if !piece.is_empty() {
                let font_id = if is_bold { bold(size) } else { regular(size) };
                job.append(piece, 0.0, TextFormat { font_id, color, ..TextFormat::default() });
            }
        }
    }
    job
}

/// A paragraph of rich text that wraps at the width it gets.
pub fn rich_label(ui: &mut Ui, text: &str, size: f32, color: Color32) -> Response {
    ui.add(egui::Label::new(rich(text, size, color)).wrap())
}

/// A check mark, ✓, drawn with lines: the same with every font.
pub fn check_mark(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let points = [vec2(-0.36, 0.02), vec2(-0.1, 0.28), vec2(0.38, -0.26)].map(|offset| center + offset * size);
    painter.add(egui::Shape::line(points.to_vec(), Stroke::new(width, color)));
}

/// A cross, ✗, drawn with lines.
pub fn cross_mark(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let d = size * 0.3;
    let stroke = Stroke::new(width, color);
    painter.line_segment([center + vec2(-d, -d), center + vec2(d, d)], stroke);
    painter.line_segment([center + vec2(-d, d), center + vec2(d, -d)], stroke);
}

/// A round arrow, ↻, for "checked again".
pub fn again_mark(painter: &Painter, center: Pos2, size: f32, color: Color32, width: f32) {
    let radius = size * 0.3;
    let (start, end) = (-FRAC_PI_2 + 0.9, -FRAC_PI_2 + TAU - 0.3);
    let at = |angle: f32| center + radius * Vec2::angled(angle);
    let points: Vec<Pos2> = (0..=20).map(|step| at(start + (end - start) * step as f32 / 20.0)).collect();
    painter.add(egui::Shape::line(points, Stroke::new(width, color)));
    // The arrow's head, at the end of the line, pointing on round.
    let along = Vec2::angled(end + FRAC_PI_2);
    let out = Vec2::angled(end);
    let base = at(end);
    let head = size * 0.16;
    painter.add(egui::Shape::convex_polygon(
        vec![base + along * head * 1.3, base + out * head, base - out * head],
        color,
        Stroke::NONE,
    ));
}

/// A filled circle with a mark on it, as the guide and the toast show for good
/// and bad news.
pub fn round_mark(painter: &Painter, center: Pos2, diameter: f32, fill: Color32, mark: Mark) {
    painter.circle_filled(center, diameter / 2.0, fill);
    let width = (diameter / 9.0).max(1.8);
    match mark {
        Mark::Check => check_mark(painter, center, diameter * 0.62, theme::WHITE, width),
        Mark::Cross => cross_mark(painter, center, diameter * 0.62, theme::WHITE, width),
        Mark::Again => again_mark(painter, center, diameter * 0.9, theme::WHITE, width),
        Mark::Warning => {
            painter.text(center, Align2::CENTER_CENTER, "!", bold(diameter * 0.62), theme::WHITE);
        }
    }
}

/// What round_mark draws on its circle.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Mark {
    Check,
    Cross,
    Again,
    Warning,
}

/// Text that wraps at width, drawn with its top-left corner at pos. Returns where it went.
pub fn wrapped(painter: &Painter, pos: Pos2, text: &str, font: FontId, color: Color32, width: f32) -> Rect {
    let galley = painter.layout(text.to_owned(), font, color, width);
    let rect = Rect::from_min_size(pos, galley.size());
    painter.galley(pos, galley, color);
    rect
}

/// How a button looks.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Look {
    Plain,
    Primary,
    Selected,
}

pub fn button(ui: &mut Ui, label: &str, look: Look, enabled: bool) -> Response {
    button_min_width(ui, label, look, enabled, 44.0)
}

/// A button at least min_width wide, for one whose label changes (Start, Pause,
/// Resume) while it should keep its size.
pub fn button_min_width(ui: &mut Ui, label: &str, look: Look, enabled: bool, min_width: f32) -> Response {
    let color = if look == Look::Plain || !enabled { theme::TEXT } else { theme::ON_ACCENT };
    let mut button = egui::Button::new(RichText::new(label).font(bold(16.0)).color(color)).min_size(vec2(min_width, 40.0));
    if look != Look::Plain {
        button = button.fill(theme::ACCENT).stroke(Stroke::new(1.0, theme::ACCENT));
    }
    ui.add_enabled(enabled, button)
}

/// One option in a row of choices. The selected one is filled, and stays filled
/// when the option is disabled: the whole button fades, so the choice still shows.
pub fn choice(ui: &mut Ui, label: &str, selected: bool, enabled: bool) -> Response {
    let color = if selected { theme::ON_ACCENT } else { theme::TEXT };
    let mut button = egui::Button::new(RichText::new(label).font(bold(16.0)).color(color)).min_size(vec2(40.0, 40.0));
    if selected {
        button = button.fill(theme::ACCENT).stroke(Stroke::new(1.0, theme::ACCENT));
    }
    ui.add_enabled(enabled, button)
}

/// A label, such as "Level", and its options side by side, the selected one
/// filled. Works in a left-to-right or a right-to-left layout; either way it
/// reads label first. Disabled, it fades but still shows the selection.
/// Returns the index of a clicked option.
pub fn choice_row(ui: &mut Ui, label: &str, options: &[&str], selected: Option<usize>, enabled: bool) -> Option<usize> {
    choice_row_each(ui, label, options, selected, &vec![enabled; options.len()])
}

/// choice_row with each option enabled on its own, one bool per option: for
/// options that can't be picked now, such as a bet you can't pay.
pub fn choice_row_each(ui: &mut Ui, label: &str, options: &[&str], selected: Option<usize>, enabled: &[bool]) -> Option<usize> {
    let mut clicked = None;
    let right_to_left = ui.layout().main_dir() == egui::Direction::RightToLeft;
    ui.scope(|ui| {
        ui.spacing_mut().button_padding.x = 12.0;
        ui.spacing_mut().item_spacing.x = 6.0;
        let label = |ui: &mut Ui| ui.label(RichText::new(label).font(regular(16.0)).color(theme::MUTED));
        if !right_to_left {
            label(ui);
            ui.add_space(4.0);
        }
        let mut each = |ui: &mut Ui, index: usize| {
            if choice(ui, options[index], selected == Some(index), enabled[index]).clicked() {
                clicked = Some(index);
            }
        };
        if right_to_left {
            (0..options.len()).rev().for_each(|index| each(ui, index));
            ui.add_space(4.0);
            label(ui);
        } else {
            (0..options.len()).for_each(|index| each(ui, index));
        }
    });
    clicked
}

/// A game's title on the left and its numbers on the right, across the top of rect.
/// Returns the bottom.
pub fn header(ui: &Ui, rect: Rect, title: &str, stats: &[(&str, String)]) -> f32 {
    let stats: Vec<Stat> = stats.iter().map(|(label, value)| Stat::new(*label, value.clone())).collect();
    header_stats(ui, rect, title, &stats)
}

/// Draws a small picture into a rect, such as a stat's icon.
pub type Picture<'a> = &'a dyn Fn(&Painter, Rect);

/// One number in the header: a small label over a big value, with optional extras.
/// Stat::new("Guesses", "3").suffix("/10"), .icon(16.0, &draw), .active(1.0).
pub struct Stat<'a> {
    pub label: String,
    pub value: String,
    /// Smaller text right after the value, such as "/10".
    pub suffix: Option<String>,
    /// A small picture before the label: its size, and how to draw it into a
    /// square that size, centered on the label's line.
    pub icon: Option<(f32, Picture<'a>)>,
    /// How strongly the line under the stat shows, from 0 (not at all) to 1:
    /// for the player whose turn it is.
    pub active: f32,
    /// The least room the stat takes across. 56 unless changed.
    pub min_width: f32,
}

impl<'a> Stat<'a> {
    pub fn new(label: impl Into<String>, value: impl Into<String>) -> Self {
        Stat { label: label.into(), value: value.into(), suffix: None, icon: None, active: 0.0, min_width: 56.0 }
    }

    pub fn suffix(mut self, suffix: impl Into<String>) -> Self {
        self.suffix = Some(suffix.into());
        self
    }

    pub fn icon(mut self, size: f32, draw: Picture<'a>) -> Self {
        self.icon = Some((size, draw));
        self
    }

    /// 1.0 or true-ish for the stat whose turn it is; in between while it fades.
    pub fn active(mut self, amount: f32) -> Self {
        self.active = amount;
        self
    }

    pub fn min_width(mut self, width: f32) -> Self {
        self.min_width = width;
        self
    }
}

impl<'a> From<(&str, String)> for Stat<'a> {
    fn from((label, value): (&str, String)) -> Self {
        Stat::new(label, value)
    }
}

/// header with Stats: suffixes, icons and an underline for whose turn it is.
/// Returns the bottom.
pub fn header_stats(ui: &Ui, rect: Rect, title: &str, stats: &[Stat]) -> f32 {
    ui.painter().text(pos2(rect.left(), rect.top() + 58.0), Align2::LEFT_BOTTOM, title, bold(30.0), theme::TEXT);
    header_numbers(ui, rect, stats);
    rect.top() + 66.0
}

/// The stats of header_stats without the title, for a game that draws them
/// later in the frame than the title.
pub fn header_numbers(ui: &Ui, rect: Rect, stats: &[Stat]) {
    let painter = ui.painter();
    let line_height = |font: FontId| painter.layout_no_wrap("0".into(), font, Color32::WHITE).size().y;
    let mut x = rect.right();
    for stat in stats.iter().rev() {
        let value_width = text_width(ui, &stat.value, bold(24.0));
        let suffix_width = stat.suffix.as_ref().map_or(0.0, |suffix| text_width(ui, suffix, bold(14.0)) + 1.0);
        let icon_width = stat.icon.map_or(0.0, |(size, _)| size + 6.0);
        let width = stat
            .min_width
            .max(value_width + suffix_width)
            .max(icon_width + text_width(ui, &stat.label, regular(14.0)));
        x -= width;
        if let Some((size, draw)) = stat.icon {
            let middle = rect.top() + 12.0 + line_height(regular(14.0)) / 2.0;
            draw(painter, Rect::from_center_size(pos2(x + size / 2.0, middle), vec2(size, size)));
        }
        painter.text(pos2(x + icon_width, rect.top() + 12.0), Align2::LEFT_TOP, &stat.label, regular(14.0), theme::MUTED);
        painter.text(pos2(x, rect.top() + 30.0), Align2::LEFT_TOP, &stat.value, bold(24.0), theme::TEXT);
        if let Some(suffix) = &stat.suffix {
            let (big, small) = (line_height(bold(24.0)), line_height(bold(14.0)));
            // Bottoms of the two sizes, lifted so that the baselines meet.
            let bottom = rect.top() + 30.0 + big - (big - small) * 0.215;
            painter.text(pos2(x + value_width + 1.0, bottom), Align2::LEFT_BOTTOM, suffix, bold(14.0), theme::MUTED);
        }
        if stat.active > 0.0 {
            let line = Rect::from_min_size(pos2(x, rect.top() + 62.0), vec2(width, 3.0));
            painter.rect_filled(line, 1.5, theme::mix(theme::PAGE, theme::ACCENT, stat.active));
        }
        x -= 24.0;
    }
}

/// The dark frame around a board.
pub fn board_frame(painter: &Painter, rect: Rect) {
    painter.rect_filled(rect.expand(10.0), 14.0, theme::BOARD);
}

/// The panel shown over the board when a game ends. Returns true when its button is clicked.
pub fn result_panel(
    ui: &mut Ui,
    over: Rect,
    title: &str,
    lines: &[String],
    score: Option<String>,
    badge: Option<&str>,
    button_label: &str,
) -> bool {
    let panel = Panel { title, lines, score, badge, buttons: &[button_label], ..Panel::default() };
    result_panel_with(ui, over, &panel).clicked.is_some()
}

/// What a result panel shows, top to bottom. Panel { title, score, ..Panel::default() }
/// for the parts you need; sized to fit whatever is in it.
#[derive(Default)]
pub struct Panel<'a> {
    pub title: &'a str,
    /// Lines under the title.
    pub lines: &'a [String],
    /// The big number.
    pub score: Option<String>,
    /// Small, muted text right after the score, such as "of 71".
    pub unit: Option<&'a str>,
    /// A yellow badge after the score, such as "New best".
    pub badge: Option<&'a str>,
    /// Room for a picture of this size in place of the score, when there is no
    /// score: result_panel_with returns where it went, for the game to draw in.
    pub drawing: Option<Vec2>,
    /// Lines under the score, the size of the lines above it.
    pub lines_below: &'a [String],
    /// Smaller lines under those, for a remark such as why it doesn't count.
    pub notes: &'a [String],
    /// The buttons along the bottom, side by side.
    pub buttons: &'a [&'a str],
    /// Which button is filled: 0, the first, unless changed.
    pub primary: usize,
}

/// Where a result panel went and what was clicked.
pub struct PanelShown {
    pub rect: Rect,
    /// The room kept for Panel::drawing, empty without one.
    pub drawing: Rect,
    /// The index of a clicked button.
    pub clicked: Option<usize>,
}

/// The panel shown over the board when a game ends, with as many parts as the game needs.
pub fn result_panel_with(ui: &mut Ui, over: Rect, panel: &Panel) -> PanelShown {
    let row_height = |font: FontId| ui.painter().layout_no_wrap(" ".into(), font, Color32::WHITE).size().y;
    let unit_width = panel.unit.map_or(0.0, |unit| text_width(ui, unit, bold(20.0)) + 8.0);
    let badge_width = panel.badge.map_or(0.0, |badge| text_width(ui, badge, bold(13.0)) + 18.0 + 10.0);
    let score_width = panel.score.as_ref().map_or(0.0, |score| text_width(ui, score, bold(34.0)) + unit_width + badge_width);
    let drawing = if panel.score.is_none() { panel.drawing } else { None };
    let button_widths: Vec<f32> = panel.buttons.iter().map(|label| text_width(ui, label, bold(16.0)) + 32.0).collect();
    let buttons_width = button_widths.iter().sum::<f32>() + 8.0 * button_widths.len().saturating_sub(1) as f32;
    let mut width = text_width(ui, panel.title, bold(22.0))
        .max(220.0)
        .max(score_width)
        .max(drawing.map_or(0.0, |size| size.x))
        .max(buttons_width);
    for line in panel.lines.iter().chain(panel.lines_below) {
        width = width.max(text_width(ui, line, regular(16.0)));
    }
    for note in panel.notes {
        width = width.max(text_width(ui, note, regular(14.0)));
    }
    let score_row = row_height(bold(34.0));
    let drawing_row = drawing.map_or(0.0, |size| size.y.max(score_row));
    let score_height = if panel.score.is_some() || drawing.is_some() { 48.0 + (drawing_row - score_row).max(0.0) } else { 0.0 };
    let notes_height = if panel.notes.is_empty() { 0.0 } else { 20.0 * panel.notes.len() as f32 + 8.0 };
    let height = 60.0 + 22.0 * panel.lines.len() as f32 + score_height + 22.0 * panel.lines_below.len() as f32 + notes_height + 56.0;
    let rect = Rect::from_center_size(over.center(), vec2(width + 64.0, height));
    // Clicks and drags on the panel shouldn't reach the board underneath.
    ui.allocate_rect(rect, Sense::click_and_drag());
    let painter = ui.painter().clone();
    painter.rect_filled(rect.translate(vec2(0.0, 8.0)), 14.0, Color32::from_rgb(8, 14, 20));
    painter.rect_filled(rect, 14.0, theme::CONTROL);
    let center = rect.center().x;
    let mut y = rect.top() + 20.0;
    y = painter.text(pos2(center, y), Align2::CENTER_TOP, panel.title, bold(22.0), theme::TEXT).bottom() + 4.0;
    for line in panel.lines {
        y = painter.text(pos2(center, y), Align2::CENTER_TOP, line, regular(16.0), theme::MUTED).bottom();
    }
    let mut drawing_rect = Rect::NOTHING;
    if let Some(score) = &panel.score {
        // The score, its unit and its badge, centered together.
        let left = center - score_width / 2.0;
        let score_rect = painter.text(pos2(left, y + 6.0), Align2::LEFT_TOP, score, bold(34.0), theme::TEXT);
        if let Some(unit) = panel.unit {
            painter.text(pos2(score_rect.right() + 8.0, score_rect.bottom() - 8.0), Align2::LEFT_BOTTOM, unit, bold(20.0), theme::MUTED);
        }
        if let Some(badge) = panel.badge {
            let badge_width = text_width(ui, badge, bold(13.0)) + 18.0;
            let badge_left = score_rect.right() + unit_width + 10.0;
            let badge_rect = Rect::from_min_size(pos2(badge_left, score_rect.center().y - 12.0), vec2(badge_width, 24.0));
            painter.rect_filled(badge_rect, 12.0, theme::YELLOW);
            painter.text(badge_rect.center(), Align2::CENTER_CENTER, badge, bold(13.0), Color32::from_rgb(74, 50, 0));
        }
        y = score_rect.bottom();
    } else if let Some(size) = drawing {
        drawing_rect = Rect::from_center_size(pos2(center, y + 6.0 + drawing_row / 2.0), size);
        y += 6.0 + drawing_row;
    }
    for line in panel.lines_below {
        y = painter.text(pos2(center, y), Align2::CENTER_TOP, line, regular(16.0), theme::MUTED).bottom();
    }
    if !panel.notes.is_empty() {
        y += 4.0;
        for note in panel.notes {
            y = painter.text(pos2(center, y), Align2::CENTER_TOP, note, regular(14.0), theme::MUTED).bottom();
        }
        y += 4.0;
    }
    let mut x = center - buttons_width / 2.0;
    let mut clicked = None;
    for (index, (label, width)) in panel.buttons.iter().zip(button_widths).enumerate() {
        let look = if index == panel.primary { Look::Primary } else { Look::Plain };
        let button_rect = Rect::from_min_size(pos2(x, y + 12.0), vec2(width, 40.0));
        if ui.put(button_rect, |ui: &mut Ui| button(ui, label, look, true)).clicked() {
            clicked = Some(index);
        }
        x += width + 8.0;
    }
    PanelShown { rect, drawing: drawing_rect, clicked }
}

/// Shapes that tell pieces apart without relying on color.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Shape {
    Circle,
    Diamond,
    Square,
    Triangle,
    Plus,
    Star,
    Cross,
    Ring,
}

/// One shape for each color in theme::PIECES. Star, Cross and Ring are there for more.
pub const SHAPES: [Shape; 5] = [Shape::Circle, Shape::Diamond, Shape::Square, Shape::Triangle, Shape::Plus];

/// One shape for each color in theme::PIECES_SIX: SHAPES, then the star for white.
pub const SHAPES_SIX: [Shape; 6] = [Shape::Circle, Shape::Diamond, Shape::Square, Shape::Triangle, Shape::Plus, Shape::Star];

/// Draws a shape filling about half of rect.
pub fn symbol(painter: &Painter, shape: Shape, color: Color32, rect: Rect) {
    let c = rect.center();
    let r = rect.width() * 0.27;
    let polygon = |points: Vec<Pos2>| egui::Shape::convex_polygon(points, color, Stroke::NONE);
    match shape {
        Shape::Circle => {
            painter.circle_filled(c, r, color);
        }
        Shape::Diamond => {
            let d = r * 1.25;
            painter.add(polygon(vec![pos2(c.x, c.y - d), pos2(c.x + d, c.y), pos2(c.x, c.y + d), pos2(c.x - d, c.y)]));
        }
        Shape::Square => {
            painter.rect_filled(Rect::from_center_size(c, vec2(r * 2.0, r * 2.0)), 0.0, color);
        }
        Shape::Triangle => {
            painter.add(polygon(vec![
                pos2(c.x, c.y - r * 1.15),
                pos2(c.x + r * 1.2, c.y + r * 0.95),
                pos2(c.x - r * 1.2, c.y + r * 0.95),
            ]));
        }
        Shape::Plus => {
            let (t, s) = (r * 0.45, r * 1.25);
            painter.rect_filled(Rect::from_center_size(c, vec2(t * 2.0, s * 2.0)), 0.0, color);
            painter.rect_filled(Rect::from_center_size(c, vec2(s * 2.0, t * 2.0)), 0.0, color);
        }
        Shape::Star => {
            // Five points. egui fills only convex shapes, so: triangles from the
            // middle, with a thin outline to smooth the edges.
            let points: Vec<Pos2> = (0..10)
                .map(|index| {
                    let angle = std::f32::consts::TAU * index as f32 / 10.0 - std::f32::consts::FRAC_PI_2;
                    let radius = if index % 2 == 0 { r * 1.35 } else { r * 0.58 };
                    c + vec2(angle.cos(), angle.sin()) * radius
                })
                .collect();
            let mut mesh = egui::Mesh::default();
            mesh.colored_vertex(c, color);
            for point in &points {
                mesh.colored_vertex(*point, color);
            }
            for index in 0..10 {
                mesh.add_triangle(0, index + 1, (index + 1) % 10 + 1);
            }
            painter.add(mesh);
            painter.add(egui::Shape::closed_line(points, Stroke::new(1.0, color)));
        }
        Shape::Cross => {
            let (t, s) = (r * 0.45, r * 1.25);
            let cross = Stroke::new(t * 2.0, color);
            let d = s / std::f32::consts::SQRT_2 * 1.2;
            painter.line_segment([pos2(c.x - d, c.y - d), pos2(c.x + d, c.y + d)], cross);
            painter.line_segment([pos2(c.x - d, c.y + d), pos2(c.x + d, c.y - d)], cross);
        }
        Shape::Ring => {
            painter.circle_stroke(c, r * 0.8, Stroke::new(r * 0.45, color));
        }
    }
}

/// An outline drawn just inside rect.
pub fn outline(painter: &Painter, rect: Rect, radius: f32, width: f32, color: Color32) {
    painter.rect_stroke(rect, radius, Stroke::new(width, color), StrokeKind::Inside);
}

// Outlines as points, and dashed lines along them.

/// The outline of a rounded rectangle, as points around it, clockwise from the
/// right end of the top edge, ending where it starts.
pub fn rounded_points(rect: Rect, radius: f32) -> Vec<Pos2> {
    let corners = [
        (pos2(rect.right() - radius, rect.top() + radius), -0.5),
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 0.5),
        (pos2(rect.left() + radius, rect.top() + radius), 1.0),
    ];
    let mut points = Vec::new();
    for (center, start) in corners {
        for step in 0..=8 {
            let angle = (start + step as f32 / 16.0) * PI;
            points.push(center + radius * vec2(angle.cos(), angle.sin()));
        }
    }
    points.push(points[0]);
    points
}

/// The outline of a circle, as points, ending where it starts.
pub fn circle_points(center: Pos2, radius: f32) -> Vec<Pos2> {
    let count = ((TAU * radius / 3.0) as usize).max(24);
    (0..=count).map(|index| center + Vec2::angled(TAU * index as f32 / count as f32) * radius).collect()
}

/// The outline of a rect whose short sides are half circles, as points,
/// clockwise from the top left, ending where it starts.
pub fn stadium_points(rect: Rect) -> Vec<Pos2> {
    let r = rect.width().min(rect.height()) / 2.0;
    let arcs = if rect.height() >= rect.width() {
        [(pos2(rect.center().x, rect.top() + r), -PI), (pos2(rect.center().x, rect.bottom() - r), 0.0)]
    } else {
        [(pos2(rect.right() - r, rect.center().y), -FRAC_PI_2), (pos2(rect.left() + r, rect.center().y), FRAC_PI_2)]
    };
    let count = ((PI * r / 3.0) as usize).max(12);
    let mut points: Vec<Pos2> = arcs
        .iter()
        .flat_map(|&(center, start)| (0..=count).map(move |index| center + Vec2::angled(start + PI * index as f32 / count as f32) * r))
        .collect();
    points.push(points[0]);
    points
}

/// A line of dashes dash long with gap between them, through points. closed
/// goes on from the last point back to the first.
pub fn dashed_line(painter: &Painter, points: &[Pos2], closed: bool, stroke: Stroke, dash: f32, gap: f32) {
    let mut path = points.to_vec();
    if closed {
        path.extend(points.first());
    }
    painter.extend(egui::Shape::dashed_line(&path, stroke, dash, gap));
}

/// A rounded rectangle's outline in dashes, starting at the right end of the top edge.
pub fn dashed_rect(painter: &Painter, rect: Rect, radius: f32, stroke: Stroke, dash: f32, gap: f32) {
    dashed_line(painter, &rounded_points(rect, radius), false, stroke, dash, gap);
}

/// A stadium's outline in dashes: see stadium_points.
pub fn dashed_stadium(painter: &Painter, rect: Rect, stroke: Stroke, dash: f32, gap: f32) {
    dashed_line(painter, &stadium_points(rect), false, stroke, dash, gap);
}

/// A circle in dashes spaced evenly all the way round, so no dash is cut short.
/// radius is the middle of the line; round_ends gives each dash round ends.
pub fn dashed_circle(painter: &Painter, center: Pos2, radius: f32, stroke: Stroke, dash: f32, gap: f32, round_ends: bool) {
    let count = ((TAU * radius / (dash + gap)).round() as usize).max(1);
    let step = TAU / count as f32;
    let length = step * dash / (dash + gap);
    for index in 0..count {
        let start = index as f32 * step;
        let points: Vec<Pos2> = (0..=6)
            .map(|k| {
                let angle = start + length * k as f32 / 6.0;
                center + radius * vec2(angle.cos(), angle.sin())
            })
            .collect();
        let ends = [points[0], points[6]];
        painter.add(egui::Shape::line(points, stroke));
        if round_ends {
            for end in ends {
                painter.circle_filled(end, stroke.width / 2.0, stroke.color);
            }
        }
    }
}

// Labels, keys and animated shapes.

/// Bold text in a rounded pill, such as a count, its left edge at left and its
/// middle at middle. padding is the room each side of the text, in text sizes.
/// Returns its shapes, to draw or to pass to popped, and its right edge.
#[allow(clippy::too_many_arguments)]
pub fn pill(painter: &Painter, text: &str, size: f32, color: Color32, fill: Color32, left: f32, middle: f32, padding: f32) -> (Vec<egui::Shape>, f32) {
    let galley = painter.layout_no_wrap(text.to_string(), bold(size), color);
    let width = (galley.size().x + size * padding * 2.0).max(size * 2.0).round();
    let height = (size * 1.4).round();
    let rect = Rect::from_min_size(pos2(left.round(), (middle - height / 2.0).round()), vec2(width, height));
    let text_at = rect.center() - galley.size() / 2.0;
    (vec![egui::Shape::rect_filled(rect, height / 2.0, fill), egui::Shape::galley(text_at, galley, color)], rect.right())
}

/// Draws shapes, popping in around center as t goes from 0 to 1: from nothing
/// and a little smaller to all there.
pub fn popped(painter: &Painter, shapes: Vec<egui::Shape>, center: Pos2, t: f32) {
    if t <= 0.0 {
        return;
    }
    if t >= 1.0 {
        painter.extend(shapes);
        return;
    }
    let shown = theme::ease_out(t);
    let grow = 0.85 + 0.15 * shown;
    let mut mesh = tessellate(painter.ctx(), shapes);
    reshape(&mut mesh, |p| center + (p - center) * grow, shown);
    painter.add(egui::Shape::mesh(mesh));
}

/// Turns shapes into one mesh, the way egui would draw them.
pub fn tessellate(ctx: &egui::Context, shapes: Vec<egui::Shape>) -> Mesh {
    let options = ctx.tessellation_options(|options| *options);
    let font_size = ctx.fonts(|fonts| fonts.font_image_size());
    let mut tessellator = Tessellator::new(ctx.pixels_per_point(), options, font_size, Vec::new());
    let mut mesh = Mesh::default();
    for shape in shapes {
        tessellator.tessellate_shape(shape, &mut mesh);
    }
    mesh
}

/// Moves every point of a mesh, and fades its colors to opacity.
pub fn reshape(mesh: &mut Mesh, place: impl Fn(Pos2) -> Pos2, opacity: f32) {
    for vertex in &mut mesh.vertices {
        vertex.pos = place(vertex.pos);
        if opacity < 1.0 {
            vertex.color = vertex.color.gamma_multiply(opacity.clamp(0.0, 1.0));
        }
    }
}

/// A button with its key beside the label, as on the web: Hit [H]. key is a
/// letter, or "enter" for the return key's arrow.
pub fn key_button(ui: &mut Ui, label: &str, key: &str, look: Look, enabled: bool) -> Response {
    ui.add_enabled_ui(enabled, |ui| {
        ui.spacing_mut().icon_spacing = 8.0;
        let filled = look != Look::Plain;
        let color = if filled && enabled { theme::ON_ACCENT } else { theme::TEXT };
        let id = Id::new(("key button", label));
        let mut button = egui::Button::new((RichText::new(label).font(bold(16.0)).color(color), Atom::custom(id, vec2(18.0, 18.0)))).min_size(vec2(68.0, 40.0));
        if filled {
            button = button.fill(theme::ACCENT).stroke(Stroke::new(1.0, theme::ACCENT));
        }
        let shown = button.atom_ui(ui);
        if let Some(rect) = shown.rect(id) {
            let background = if filled { theme::ACCENT } else { theme::CONTROL };
            let faded = theme::mix(background, color, 0.55);
            ui.painter().rect_stroke(rect, 4.0, Stroke::new(1.0, faded), StrokeKind::Inside);
            if key == "enter" {
                enter_key(ui.painter(), rect, faded);
            } else {
                ui.painter().text(rect.center(), Align2::CENTER_CENTER, key, bold(12.0), faded);
            }
        }
        shown.response
    })
    .inner
}

/// The return key's arrow, ↵, in the middle of rect.
pub fn enter_key(painter: &Painter, rect: Rect, color: Color32) {
    let c = rect.center();
    let stroke = Stroke::new(1.0, color);
    painter.add(egui::Shape::line(vec![c + vec2(3.0, -4.0), c + vec2(3.0, 1.0), c + vec2(-2.0, 1.0)], stroke));
    painter.add(egui::Shape::convex_polygon(vec![c + vec2(-4.0, 1.0), c + vec2(-1.0, -2.0), c + vec2(-1.0, 4.0)], color, Stroke::NONE));
}
