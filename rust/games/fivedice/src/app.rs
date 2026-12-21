//! Five Dice on the screen: the dice, the score sheet, the numbers, the buttons
//! and the animations. Every rule comes from self.rules, so this runs on a
//! learner's functions too.

use std::sync::Arc;

use kit::egui::epaint::RectShape;
use kit::egui::text::{LayoutJob, TextFormat};
use kit::egui::{
    Align, Align2, Color32, CursorIcon, Event, Galley, Key, Layout, Painter, Rect, Response, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo,
    WidgetType, pos2, vec2,
};
use kit::ui::{self, Look, Stat};
use kit::{Random, storage, theme};

use crate::model::{BONUS_AT, CATEGORIES, Category, DICE_COUNT, GameState, LOWER, ROLLS_PER_TURN, TUMBLE_TIME, TURNS, UPPER};
use crate::{Rules, dice, state};

const BEST_KEY: &str = "fivedice.best";

/// The widest the game gets, as on the web.
const MAX_WIDTH: f32 = 704.0;
/// Each die starts to tumble this long after the one on its left, in seconds.
const STAGGER: f32 = 0.045;
/// The dice land this long after a roll: what they make shows up then.
const LAND: f32 = 0.43;
/// How long the tags and the scores take to pop up.
const APPEAR: f32 = 0.18;
/// The row scored last lights up for this long, and its score pops for this long.
const FLASH: f32 = 0.9;
const POP: f32 = 0.26;
/// How long a die takes to stand up or sit down, and to turn yellow.
const LIFT: f32 = 0.15;
/// The result panel waits this long after the last row is scored.
const RESULT_WAIT: f32 = 0.5;
/// The height of a section's title on the sheet, Upper or Lower.
const HEADING: f32 = 22.0;

const PAPER: Color32 = Color32::from_rgb(251, 252, 253);
const PAPER_LINE: Color32 = Color32::from_rgb(221, 229, 234);
/// Text on the yellow tags.
const ON_YELLOW: Color32 = Color32::from_rgb(74, 50, 0);

/// The numbers under the dice: white, faint, on the table.
fn key_text() -> Color32 {
    theme::mix(theme::BOARD, theme::WHITE, 0.4)
}

fn key_edge() -> Color32 {
    theme::mix(theme::BOARD, theme::WHITE, 0.22)
}

/// The keys in the line under the game.
fn hint_key() -> Color32 {
    theme::mix(theme::PAGE, theme::MUTED, 0.6)
}

// The tumble, as on the web: each property goes through its keyframes, (time,
// value) with time from 0 to 1, eased from each one to the next.
const FADE: [(f32, f32); 3] = [(0.0, 0.0), (0.55, 1.0), (1.0, 1.0)];
/// Up and down, as a part of the die's size.
const DROP: [(f32, f32); 4] = [(0.0, -0.55), (0.55, 0.05), (0.78, -0.03), (1.0, 0.0)];
/// Turning, in degrees clockwise, for a die that spins that way.
const SPIN: [(f32, f32); 4] = [(0.0, -250.0), (0.55, 14.0), (0.78, -4.0), (1.0, 0.0)];
const GROW: [(f32, f32); 4] = [(0.0, 0.7), (0.55, 1.04), (0.78, 1.0), (1.0, 1.0)];
/// The pips show once the die is about to land.
const PIPS_AT: f32 = 0.4;

/// CSS's cubic-bezier() easing: how far along it looks at x, from 0 to 1.
fn bezier(x1: f32, y1: f32, x2: f32, y2: f32, x: f32) -> f32 {
    let curve = |t: f32, a: f32, b: f32| 3.0 * a * (1.0 - t) * (1.0 - t) * t + 3.0 * b * (1.0 - t) * t * t + t * t * t;
    if x <= 0.0 {
        return 0.0;
    }
    if x >= 1.0 {
        return 1.0;
    }
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if curve(middle, x1, x2) < x {
            low = middle;
        } else {
            high = middle;
        }
    }
    curve((low + high) / 2.0, y1, y2)
}

/// The value of an animated property at t, from 0 to 1 (before 0, its first value).
fn keyframes(frames: &[(f32, f32)], t: f32) -> f32 {
    if t <= 0.0 {
        return frames[0].1;
    }
    for pair in frames.windows(2) {
        let ((start, value), (end, goal)) = (pair[0], pair[1]);
        if t <= end {
            return value + (goal - value) * bezier(0.25, 0.6, 0.3, 1.0, (t - start) / (end - start));
        }
    }
    frames[frames.len() - 1].1
}

/// value moved toward goal by step, without going past it.
fn approach(value: f32, goal: f32, step: f32) -> f32 {
    if value < goal { (value + step).min(goal) } else { (value - step).max(goal) }
}

fn points(amount: u32) -> String {
    if amount == 1 { "1 point".to_string() } else { format!("{amount} points") }
}

/// Bold text with spacing (in text sizes) between the letters, as the web's letter-spacing.
fn spaced(painter: &Painter, text: &str, size: f32, color: Color32, spacing: f32) -> Arc<Galley> {
    let mut job = LayoutJob::default();
    job.append(text, 0.0, TextFormat { font_id: ui::bold(size), color, extra_letter_spacing: spacing * size, ..TextFormat::default() });
    painter.layout_job(job)
}

/// A key on the keyboard, as the web's kbd: its name in a thin box, edge
/// colored. "up" and "down" draw arrows. Adds its shapes and returns its right edge.
#[allow(clippy::too_many_arguments)]
fn key_box(painter: &Painter, shapes: &mut Vec<Shape>, label: &str, size: f32, color: Color32, edge: Color32, left: f32, middle: f32, padding: f32) -> f32 {
    let galley = (!matches!(label, "up" | "down")).then(|| painter.layout_no_wrap(label.to_string(), ui::bold(size), color));
    let width = galley.as_ref().map_or((size * 1.3).round(), |galley| galley.size().x.round() + 2.0 * padding + 2.0);
    let height = (size * 1.45).round();
    let rect = Rect::from_min_size(pos2(left.round(), (middle - height / 2.0).round()), vec2(width, height));
    shapes.push(Shape::Rect(RectShape::new(rect, 4.0, Color32::TRANSPARENT, Stroke::new(1.0, edge), StrokeKind::Inside)));
    let c = rect.center();
    match galley {
        Some(galley) => shapes.push(Shape::galley(c - galley.size() / 2.0, galley, color)),
        None if label == "up" => shapes.push(Shape::convex_polygon(vec![c + vec2(0.0, -3.5), c + vec2(3.5, 2.0), c + vec2(-3.5, 2.0)], color, Stroke::NONE)),
        None => shapes.push(Shape::convex_polygon(vec![c + vec2(0.0, 3.5), c + vec2(-3.5, -2.0), c + vec2(3.5, -2.0)], color, Stroke::NONE)),
    }
    rect.right()
}

/// How one die moves.
#[derive(Clone, Copy)]
struct DieLook {
    /// The roll that threw it, or None while it waits for the turn's first roll.
    thrown: Option<u32>,
    /// Seconds since it was thrown.
    age: f32,
    /// How far it stands up, as a part of its size.
    lift: f32,
    /// How far it has turned yellow, from 0 to 1: kept dice do.
    kept: f32,
}

/// Where everything on the table goes.
#[derive(Clone)]
struct Places {
    narrow: bool,
    font: f32,
    row_pad: f32,
    height: f32,
    die_boxes: Vec<Rect>,
    /// Each die with its label: what a click keeps.
    die_rects: Vec<Rect>,
    roll: Rect,
    made: Rect,
    sheet: Rect,
    sections: Vec<Rect>,
    rows: Vec<(Category, Rect)>,
    bonus: Rect,
    total: Rect,
}

/// Something a click or a key asks for, done once the frame is drawn.
enum Action {
    Roll,
    Keep(usize),
    Score(Category),
    NewGame,
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    looks: [DieLook; DICE_COUNT],
    /// Seconds since the last roll, and the roll it was.
    roll_age: f32,
    roll_seen: u32,
    /// Seconds since a row was scored, and which.
    scored_age: f32,
    scored_seen: (Option<Category>, usize),
    over_for: f32,
    /// The row of the sheet that the arrow keys are on.
    focus: Option<Category>,
    /// Whether something moves or waits, so the window has to keep drawing.
    busy: bool,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        Self::with_random(rules, Random::new())
    }

    /// The game with its own random numbers, so a test can know the dice.
    pub fn with_random(rules: Rules, random: Random) -> Self {
        let state = state::start_game(state::read_best(storage::get(BEST_KEY)), 0);
        App {
            rules,
            random,
            roll_seen: state.roll_count,
            state,
            looks: [DieLook { thrown: None, age: 99.0, lift: 0.0, kept: 0.0 }; DICE_COUNT],
            roll_age: 99.0,
            scored_age: 99.0,
            scored_seen: (None, 0),
            over_for: 0.0,
            focus: None,
            busy: false,
            board_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Puts the game in a state, for tests and pictures.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// The row the arrow keys are on.
    pub fn focus(&self) -> Option<Category> {
        self.focus
    }

    /// Where the table was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    // Actions

    fn change(&mut self, next: GameState) {
        if next.best != self.state.best {
            storage::set(BEST_KEY, i64::from(next.best));
        }
        self.state = next;
    }

    pub fn roll(&mut self) {
        let random = &mut self.random;
        let next = state::roll(&self.rules, &self.state, &mut || random.next_f64());
        self.change(next);
    }

    pub fn keep(&mut self, index: usize) {
        self.change(state::keep(&self.state, index));
    }

    pub fn score(&mut self, category: Category) {
        self.change(state::score(&self.rules, &self.state, category));
        self.focus = None;
    }

    pub fn new_game(&mut self) {
        self.change(state::new_game(&self.state));
        self.focus = None;
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::Roll => self.roll(),
            Action::Keep(index) => self.keep(index),
            Action::Score(category) => self.score(category),
            Action::NewGame => self.new_game(),
        }
    }

    // What is going on

    pub fn result_shown(&self) -> bool {
        state::is_over(&self.state) && self.over_for > RESULT_WAIT
    }

    fn open_rows(&self) -> Vec<Category> {
        CATEGORIES.into_iter().filter(|&category| state::can_score(&self.state, category)).collect()
    }

    /// What is going on, for the line under the table.
    pub fn describe(&self) -> String {
        let state = &self.state;
        if state::is_over(state) {
            let total = (self.rules.total_score)(&state.sheet);
            let record = if total > state.best_before { " A new best!" } else { "" };
            return format!("Game over with {}.{record}", points(total));
        }
        if state.rolls == 0 {
            let scored = state.last.map_or(String::new(), |last| format!("{}: {}. ", last.name(), points(state.sheet.get(&last).copied().unwrap_or(0))));
            return format!("{scored}Turn {} of {TURNS}: roll the dice.", state::turn_number(&state.sheet));
        }
        let made = state::made_of(&self.rules, &state.dice);
        let faces: Vec<String> = state.dice.iter().map(u32::to_string).collect();
        let mut rolled = format!("Roll {} of {ROLLS_PER_TURN}: {}", state.rolls, faces.join(" "));
        if made.is_empty() {
            rolled.push('.');
        } else {
            rolled += &format!(" ({}).", made.join(", ").to_lowercase());
        }
        if state.rolls < ROLLS_PER_TURN { format!("{rolled} Keep dice and roll again, or pick a row.") } else { format!("{rolled} Pick a row to score.") }
    }

    // Input

    /// 1 to 5 keep dice, Space or R rolls, the arrows go through the open rows
    /// of the sheet and Enter scores one, or starts a new game once this one is
    /// over. Holding a key down doesn't repeat it, except for the arrows.
    fn handle_keys(&mut self, ui: &Ui) {
        let mut keys = Vec::new();
        ui.input_mut(|input| {
            // Taken out, so that Space and Enter don't also press a button that has the focus.
            input.events.retain(|event| match event {
                Event::Key { key, pressed: true, repeat, modifiers, .. }
                    if Self::is_game_key(*key) && !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
                {
                    if !repeat || matches!(key, Key::ArrowUp | Key::ArrowDown | Key::ArrowLeft | Key::ArrowRight) {
                        keys.push(*key);
                    }
                    false
                }
                _ => true,
            });
        });
        for key in keys {
            self.press(key);
        }
    }

    fn is_game_key(key: Key) -> bool {
        matches!(
            key,
            Key::Num1
                | Key::Num2
                | Key::Num3
                | Key::Num4
                | Key::Num5
                | Key::Space
                | Key::R
                | Key::Enter
                | Key::ArrowUp
                | Key::ArrowDown
                | Key::ArrowLeft
                | Key::ArrowRight
        )
    }

    fn press(&mut self, key: Key) {
        match key {
            Key::Num1 => self.keep(0),
            Key::Num2 => self.keep(1),
            Key::Num3 => self.keep(2),
            Key::Num4 => self.keep(3),
            Key::Num5 => self.keep(4),
            Key::Space | Key::R => self.roll(),
            Key::Enter if state::is_over(&self.state) => self.new_game(),
            Key::Enter => {
                if let Some(category) = self.focus.filter(|&category| state::can_score(&self.state, category)) {
                    self.score(category);
                }
            }
            _ => self.move_focus(key),
        }
    }

    /// Up and down go through the open rows; left and right jump to the other half.
    fn move_focus(&mut self, key: Key) {
        let rows = self.open_rows();
        let Some(at) = self.focus.and_then(|focus| rows.iter().position(|&row| row == focus)) else {
            self.focus = rows.first().copied();
            return;
        };
        match key {
            Key::ArrowUp => self.focus = Some(rows[at.saturating_sub(1)]),
            Key::ArrowDown => self.focus = Some(rows[(at + 1).min(rows.len() - 1)]),
            _ => {
                let focus = rows[at];
                let in_upper = UPPER.contains(&focus);
                if (key == Key::ArrowRight) != in_upper {
                    return;
                }
                let (here, there): (&[Category], &[Category]) = if in_upper { (&UPPER, &LOWER) } else { (&LOWER, &UPPER) };
                let line = here.iter().position(|&row| row == focus).unwrap_or(0);
                let closest = rows
                    .iter()
                    .filter_map(|&row| there.iter().position(|&each| each == row).map(|index| (index.abs_diff(line), index, row)))
                    .min_by_key(|&(distance, index, _)| (distance, index));
                if let Some((_, _, row)) = closest {
                    self.focus = Some(row);
                }
            }
        }
    }

    // Time

    fn animate(&mut self, seconds: f32, hovered_die: Option<usize>) {
        let state = &self.state;
        if state.roll_count != self.roll_seen {
            self.roll_seen = state.roll_count;
            self.roll_age = 0.0;
        } else {
            self.roll_age += seconds;
        }
        let rolled = state.rolls > 0;
        let can_keep = state::can_keep(state);
        let mut busy = self.roll_age < LAND + APPEAR;
        for (index, look) in self.looks.iter_mut().enumerate() {
            let thrown = rolled.then_some(state.rolled_at[index]);
            if thrown != look.thrown {
                look.thrown = thrown;
                look.age = 0.0;
            } else {
                look.age += seconds;
            }
            let kept = rolled && state::is_kept(state, index);
            let hovered = can_keep && hovered_die == Some(index);
            let lift = match (kept, hovered) {
                (true, true) => 0.13,
                (true, false) => 0.1,
                (false, true) => 0.05,
                (false, false) => 0.0,
            };
            look.lift = approach(look.lift, lift, seconds / LIFT * 0.1);
            look.kept = approach(look.kept, if kept { 1.0 } else { 0.0 }, seconds / LIFT);
            busy |= look.lift != lift || look.kept != f32::from(u8::from(kept)) || look.age < index as f32 * STAGGER + TUMBLE_TIME;
        }
        let scored = (state.last, state.sheet.len());
        if scored != self.scored_seen {
            self.scored_seen = scored;
            self.scored_age = 0.0;
        } else {
            self.scored_age += seconds;
        }
        busy |= self.scored_age < FLASH;
        let over = state::is_over(state);
        self.over_for = if over { self.over_for + seconds } else { 0.0 };
        busy |= over && self.over_for <= RESULT_WAIT;
        if self.focus.is_some_and(|focus| !state::can_score(state, focus)) {
            self.focus = None;
        }
        self.busy = busy;
    }

    // Where things go

    fn roll_size(ui: &Ui, narrow: bool) -> (f32, f32) {
        let label = ui::text_width(ui, "Roll", ui::bold(17.0));
        if narrow {
            return ((label + 10.0 + 32.0 + 40.0).max(120.0), 44.0);
        }
        let key = ui::text_width(ui, "Space", ui::bold(13.0)) + 10.0;
        ((label + 10.0 + 32.0 + 10.0 + key + 40.0).max(136.0).round(), 48.0)
    }

    /// Works out where everything on the table goes, for a table width wide with
    /// its top-left corner at left, top. Sizes follow the width, as on the web.
    fn place(ui: &Ui, left: f32, top: f32, width: f32) -> Places {
        let cqi = width / 100.0;
        let narrow = width < 512.0;
        let pad = (2.0 * cqi).clamp(6.0, 12.0);
        let tray_side = (2.0 * cqi).clamp(4.0, 16.0);
        let dice_gap = (2.5 * cqi).clamp(8.0, 20.0);
        let (roll_width, roll_height) = Self::roll_size(ui, narrow);
        let inner_left = left + pad + tray_side;
        let inner_width = width - 2.0 * pad - 2.0 * tray_side;
        let dice_width = if narrow { inner_width } else { inner_width - (5.0 * cqi).clamp(16.0, 40.0) - roll_width };
        let die = ((dice_width - 4.0 * dice_gap) / 5.0).floor();
        let y = top + pad + (1.5 * cqi).clamp(4.0, 12.0);
        let die_boxes: Vec<Rect> =
            (0..DICE_COUNT).map(|index| Rect::from_min_size(pos2((inner_left + index as f32 * (die + dice_gap)).round(), y.round()), vec2(die, die))).collect();
        let die_rects = die_boxes.iter().map(|each| Rect::from_min_size(each.min, vec2(die, die + 6.0 + 20.0))).collect();
        let dice_bottom = y + die + 6.0 + 20.0;
        let roll_left = (inner_left + inner_width - roll_width).round();
        let (roll, made, tray_bottom) = if narrow {
            let row = dice_bottom + 4.0;
            let height = roll_height.max(28.0);
            let roll = Rect::from_min_size(pos2(roll_left, (row + (height - roll_height) / 2.0).round()), vec2(roll_width, roll_height));
            let made = Rect::from_min_size(pos2(inner_left.round(), row.round()), vec2((inner_width - roll_width - 8.0).round(), height));
            (roll, made, row + height)
        } else {
            let roll = Rect::from_min_size(pos2(roll_left, (y + (die + 26.0 - roll_height) / 2.0).round()), vec2(roll_width, roll_height));
            let made = Rect::from_min_size(pos2(inner_left.round(), (dice_bottom + 6.0).round()), vec2(inner_width.round(), 28.0));
            (roll, made, dice_bottom + 6.0 + 28.0)
        };

        let sheet_top = tray_bottom + (2.5 * cqi).clamp(8.0, 16.0);
        let (pad_y, pad_x, gap) = ((2.0 * cqi).clamp(6.0, 12.0), (2.5 * cqi).clamp(8.0, 18.0), (4.0 * cqi).clamp(12.0, 32.0));
        let row_height = (5.0 * cqi).clamp(30.0, 34.0).round();
        let sheet_width = width - 2.0 * pad;
        let section_width = ((sheet_width - 2.0 * pad_x - gap) / 2.0).round();
        let sheet_height = (2.0 * pad_y + HEADING + 8.0 * row_height).round();
        let sheet = Rect::from_min_size(pos2((left + pad).round(), sheet_top.round()), vec2(sheet_width.round(), sheet_height));
        let mut sections = Vec::new();
        let mut rows = Vec::new();
        for (half, names) in [&UPPER[..], &LOWER[..]].into_iter().enumerate() {
            let section_left = (left + pad + pad_x + half as f32 * (section_width + gap)).round();
            let section = Rect::from_min_size(pos2(section_left, (sheet_top + pad_y).round()), vec2(section_width, HEADING + 8.0 * row_height));
            sections.push(section);
            for (index, &category) in names.iter().enumerate() {
                rows.push((
                    category,
                    Rect::from_min_size(pos2(section.left(), section.top() + HEADING + index as f32 * row_height), vec2(section_width, row_height)),
                ));
            }
        }
        let line = |section: Rect, index: usize| {
            Rect::from_min_size(pos2(section.left(), section.top() + HEADING + index as f32 * row_height), vec2(section_width, row_height))
        };
        Places {
            narrow,
            font: (2.5 * cqi).clamp(13.0, 16.0).round(),
            row_pad: if narrow { 4.0 } else { 8.0 },
            height: (sheet_top + sheet_height + pad - top).round(),
            die_boxes,
            die_rects,
            roll,
            made,
            sheet,
            bonus: line(sections[0], UPPER.len()),
            total: line(sections[1], LOWER.len()),
            sections,
            rows,
        }
    }

    // Drawing

    fn draw_dice(&self, painter: &Painter, places: &Places, hovered: Option<usize>) {
        let state = &self.state;
        let rolled = state.rolls > 0;
        let can_keep = state::can_keep(state);
        for (index, &square) in places.die_boxes.iter().enumerate() {
            let Some(&face) = state.dice.get(index) else { continue };
            let look = self.looks[index];
            let kept = rolled && state::is_kept(state, index);
            if !rolled {
                painter.add(dice::waiting(square));
            } else {
                let outline = look.kept.max(if can_keep && hovered == Some(index) { 0.6 } else { 0.0 });
                let fill = theme::mix(dice::DIE, theme::YELLOW, look.kept);
                let t = (look.age - index as f32 * STAGGER) / TUMBLE_TIME;
                if t < 1.0 {
                    let spin = if (look.thrown.unwrap_or(0) as usize + index).is_multiple_of(2) { 1.0 } else { -1.0 };
                    let at = square.translate(vec2(0.0, keyframes(&DROP, t) * square.width()));
                    let shapes = dice::die(painter, at, face, fill, outline, t >= PIPS_AT);
                    dice::turned(painter, shapes, at.center(), spin * keyframes(&SPIN, t), keyframes(&GROW, t), keyframes(&FADE, t));
                } else {
                    let at = square.translate(vec2(0.0, (-look.lift * square.width()).round()));
                    painter.extend(dice::die(painter, at, face, fill, outline, true));
                }
            }
            let middle = square.bottom() + 6.0 + 10.0;
            if kept {
                let galley = spaced(painter, "KEPT", 12.0, theme::YELLOW, 0.06);
                painter.galley(pos2(square.center().x - galley.size().x / 2.0, middle - galley.size().y / 2.0), galley, theme::YELLOW);
            } else {
                let label = (index + 1).to_string();
                let width = painter.layout_no_wrap(label.clone(), ui::bold(12.0), key_text()).size().x + 12.0;
                let mut shapes = Vec::new();
                key_box(painter, &mut shapes, &label, 12.0, key_text(), key_edge(), square.center().x - width / 2.0, middle, 5.0);
                painter.extend(shapes);
            }
        }
    }

    /// The Roll button, with a dot for each roll left and its key.
    fn draw_roll(&self, painter: &Painter, places: &Places) {
        let enabled = state::can_roll(&self.state);
        let rect = places.roll;
        let fill = if enabled { theme::ACCENT } else { theme::mix(theme::BOARD, theme::ACCENT, 0.35) };
        let ink = if enabled { theme::ON_ACCENT } else { theme::mix(theme::BOARD, theme::ON_ACCENT, 0.35) };
        painter.rect_filled(rect, 10.0, fill);
        let left_over = if enabled { ROLLS_PER_TURN - self.state.rolls } else { 0 };
        let label = painter.layout_no_wrap("Roll".to_string(), ui::bold(17.0), ink);
        let key = if places.narrow { None } else { Some(painter.layout_no_wrap("Space".to_string(), ui::bold(13.0), ink)) };
        let width = label.size().x + 10.0 + 32.0 + key.as_ref().map_or(0.0, |key| 10.0 + key.size().x + 10.0);
        let mut x = (rect.center().x - width / 2.0).round();
        let middle = rect.center().y;
        let label_width = label.size().x;
        painter.galley(pos2(x, middle - label.size().y / 2.0), label, ink);
        x += label_width + 10.0;
        for index in 0..ROLLS_PER_TURN {
            let center = pos2(x + 4.0 + index as f32 * 12.0, middle);
            if index < left_over {
                painter.circle_filled(center, 4.0, ink);
            } else {
                painter.circle_stroke(center, 3.25, Stroke::new(1.5, ink));
            }
        }
        if key.is_some() {
            let mut shapes = Vec::new();
            let faded = theme::mix(fill, ink, 0.6);
            key_box(painter, &mut shapes, "Space", 13.0, faded, faded, x + 32.0 + 10.0, middle, 4.0);
            painter.extend(shapes);
        }
    }

    /// The combinations the dice make, as yellow tags under them.
    fn draw_made(&self, painter: &Painter, places: &Places) {
        if self.state.rolls == 0 {
            return;
        }
        let size = if places.narrow { 11.0 } else { 13.0 };
        let padding = if places.narrow { 7.0 } else { 10.0 } / size;
        let t = (self.roll_age - LAND) / APPEAR;
        let names = state::made_of(&self.rules, &self.state.dice);
        // Into lines, when they don't fit side by side.
        let mut lines: Vec<Vec<(&str, f32)>> = vec![Vec::new()];
        let mut width = 0.0;
        for name in names {
            let each = ui::pill(painter, name, size, ON_YELLOW, theme::YELLOW, 0.0, 0.0, padding).1;
            if !lines[lines.len() - 1].is_empty() && width + each > places.made.width() {
                lines.push(Vec::new());
                width = 0.0;
            }
            lines.last_mut().expect("a line").push((name, each));
            width += each + 6.0;
        }
        let height = (size * 1.4).round();
        let mut middle = places.made.center().y - ((lines.len() as f32 - 1.0) * (height + 4.0)) / 2.0;
        for line in lines {
            let mut x = places.made.left();
            for (name, each) in line {
                let (shapes, right) = ui::pill(painter, name, size, ON_YELLOW, theme::YELLOW, x, middle, padding);
                ui::popped(painter, shapes, pos2((x + right) / 2.0, middle), t);
                x += each + 6.0;
            }
            middle += height + 4.0;
        }
    }

    /// The score sheet, a card on the table with a column for each half.
    fn draw_sheet(&self, painter: &Painter, places: &Places, total: u32, hovered: Option<Category>) {
        let state = &self.state;
        let (font, row_pad) = (places.font, places.row_pad);
        painter.rect_filled(places.sheet, 10.0, PAPER);
        for (section, title) in places.sections.iter().zip(["UPPER", "LOWER"]) {
            let galley = spaced(painter, title, 12.0, theme::MUTED, 0.08);
            painter.galley(pos2(section.left() + row_pad, section.top() + 9.0 - galley.size().y / 2.0), galley, theme::MUTED);
        }
        for &(category, rect) in &places.rows {
            self.draw_row(painter, places, category, rect, hovered == Some(category));
        }

        let rect = places.bonus;
        painter.rect_filled(Rect::from_min_size(rect.min, vec2(rect.width(), 2.0)), 0.0, PAPER_LINE);
        let name = painter.text(pos2(rect.left() + row_pad, rect.center().y), Align2::LEFT_CENTER, "Bonus", ui::regular(font), theme::TEXT);
        let progress = format!("{} of {BONUS_AT}", state::upper_sum(&state.sheet));
        painter.text(
            pos2(name.right() + (font / 2.0).floor(), rect.center().y + 1.0),
            Align2::LEFT_CENTER,
            progress,
            ui::regular((font * 0.8125).round()),
            theme::MUTED,
        );
        let bonus = (self.rules.upper_bonus)(&state.sheet);
        let shown = if bonus > 0 || state::is_upper_done(&state.sheet) { bonus.to_string() } else { "–".to_string() };
        painter.text(pos2(rect.right() - row_pad, rect.center().y), Align2::RIGHT_CENTER, shown, ui::bold(font), theme::TEXT);

        let rect = places.total;
        painter.rect_filled(Rect::from_min_size(rect.min, vec2(rect.width(), 2.0)), 0.0, PAPER_LINE);
        painter.text(pos2(rect.left() + row_pad, rect.center().y), Align2::LEFT_CENTER, "Total", ui::bold(font), theme::TEXT);
        painter.text(pos2(rect.right() - row_pad, rect.center().y), Align2::RIGHT_CENTER, total.to_string(), ui::bold((font * 1.125).round()), theme::TEXT);
    }

    /// One row of the sheet: its name, and what it scored or would score.
    fn draw_row(&self, painter: &Painter, places: &Places, category: Category, rect: Rect, hovered: bool) {
        let state = &self.state;
        let (font, row_pad) = (places.font, places.row_pad);
        let scored = state.sheet.get(&category).copied();
        let open = scored.is_none() && state.rolls > 0;
        let is_last = scored.is_some() && state.last == Some(category);
        if is_last && self.scored_age < FLASH {
            painter.rect_filled(rect, 0.0, theme::mix(PAPER, theme::YELLOW, 0.6 * (1.0 - theme::ease_out(self.scored_age / FLASH))));
        } else if open && hovered && !self.result_shown() {
            painter.rect_filled(rect, 0.0, theme::mix(PAPER, theme::ACCENT, 0.12));
        }
        painter.hline(rect.x_range(), rect.top() + 0.5, Stroke::new(1.0, PAPER_LINE));

        let mut x = rect.left() + row_pad;
        if let Some(face) = UPPER.iter().position(|&each| each == category) {
            let size = (font * 1.125).round();
            dice::mini_die(painter, Rect::from_min_size(pos2(x, (rect.center().y - size / 2.0).round()), vec2(size, size)), face as u32 + 1, theme::TEXT);
            x += size + (font / 2.0).floor();
        }
        painter.text(pos2(x, rect.center().y), Align2::LEFT_CENTER, category.name(), ui::regular(font), theme::TEXT);

        let right = rect.right() - row_pad;
        if let Some(score) = scored {
            let galley = painter.layout_no_wrap(score.to_string(), ui::bold(font), theme::TEXT);
            let place = Rect::from_min_size(pos2(right - galley.size().x, rect.center().y - galley.size().y / 2.0), galley.size());
            let shape = Shape::galley(place.min, galley, theme::TEXT);
            if is_last && self.scored_age < POP {
                // It pops in from bigger, around the middle of its column.
                let middle = pos2(right - place.width().max((font * 2.25).round()) / 2.0, place.center().y);
                let grow = 1.5 - 0.5 * theme::ease_out(self.scored_age / POP);
                let mut mesh = ui::tessellate(painter.ctx(), vec![shape]);
                ui::reshape(&mut mesh, |p| middle + (p - middle) * grow, 1.0);
                painter.add(Shape::mesh(mesh));
            } else {
                painter.add(shape);
            }
        } else if open {
            let preview = (self.rules.score_for)(category, &state.dice);
            self.draw_preview(painter, font, &preview.to_string(), preview == 0, right, rect.center().y);
        }
        if open && self.focus == Some(category) {
            painter.rect_stroke(rect.expand(1.0), 6.0, Stroke::new(3.0, theme::ACCENT), StrokeKind::Inside);
        }
    }

    /// What a row would score: in a dashed box, so it never looks written down.
    fn draw_preview(&self, painter: &Painter, font: f32, text: &str, zero: bool, right: f32, middle: f32) {
        let (edge, color) = if zero { (PAPER_LINE, theme::MUTED) } else { (theme::ACCENT, theme::ACCENT) };
        let galley = painter.layout_no_wrap(text.to_string(), if zero { ui::regular(font) } else { ui::bold(font) }, color);
        let width = (font * 2.25).round().max(galley.size().x + (font * 0.75).round() + 4.0);
        let height = (font * 1.15).round() + 4.0;
        let rect = Rect::from_min_size(pos2(right - width, (middle - height / 2.0).round()), vec2(width, height));
        let mut shapes = Shape::dashed_line(&ui::rounded_points(rect.shrink(0.75), 6.0), Stroke::new(1.5, edge), 4.0, 3.0);
        shapes.push(Shape::galley(rect.center() - galley.size() / 2.0, galley, color));
        ui::popped(painter, shapes, rect.center(), (self.roll_age - LAND) / APPEAR);
    }

    /// The keys to play with, in a line under the table, if it fits before right.
    fn draw_keys(&self, painter: &Painter, left: f32, middle: f32, right: f32) {
        let parts = [
            (true, "1"),
            (false, "–"),
            (true, "5"),
            (false, " keep a die · "),
            (true, "Space"),
            (false, " or "),
            (true, "R"),
            (false, " roll · "),
            (true, "up"),
            (false, " "),
            (true, "down"),
            (false, " and "),
            (true, "Enter"),
            (false, " score a row"),
        ];
        let mut shapes = Vec::new();
        let mut x = left;
        for (key, label) in parts {
            if key {
                x = key_box(painter, &mut shapes, label, 11.0, hint_key(), hint_key(), x, middle, 3.0);
            } else {
                let galley = painter.layout_no_wrap(label.to_string(), ui::regular(14.0), theme::MUTED);
                let width = galley.size().x;
                shapes.push(Shape::galley(pos2(x, middle - galley.size().y / 2.0), galley, theme::MUTED));
                x += width;
            }
        }
        if x <= right {
            painter.extend(shapes);
        }
    }
}

/// A part of the table that can be clicked, named for screen readers and tests.
fn clickable(ui: &Ui, rect: Rect, id: impl std::hash::Hash, label: &str, enabled: bool) -> Response {
    let response = ui.interact(rect, ui.id().with(id), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, label));
    if enabled { response.on_hover_cursor(CursorIcon::PointingHand) } else { response }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        let state = self.state.clone();
        let total = (self.rules.total_score)(&state.sheet);

        // The table's width: the web's, or narrower when the window is short.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let top = area.top() + 66.0 + 24.0;
        // Room for the table, two lines under it and the buttons.
        let room = area.bottom() - top - 10.0 - 10.0 - 48.0 - 14.0 - 40.0;
        let mut width = area.width().min(MAX_WIDTH) - 20.0;
        for _ in 0..4 {
            let height = Self::place(ui, 0.0, 0.0, width).height;
            if height <= room {
                break;
            }
            // Narrower than that, the sheet's names no longer fit: the window has to be taller.
            width = width.min(460.0).max((width * room / height).floor());
        }
        let column = Rect::from_min_size(pos2((area.center().x - (width + 20.0) / 2.0).round(), area.top()), vec2(width + 20.0, area.height()));
        let turn = Stat::new("Turn", state::turn_number(&state.sheet).to_string()).suffix(format!("/{TURNS}"));
        ui::header_stats(ui, column, "Five Dice", &[turn, Stat::new("Score", total.to_string()), Stat::new("Best", state.best.to_string())]);
        let places = Self::place(ui, column.left() + 10.0, top, width);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top), vec2(width, places.height));
        self.board_rect = board;

        // What can be clicked.
        let mut action = None;
        let can_keep = state::can_keep(&state);
        let mut hovered_die = None;
        for (index, &rect) in places.die_rects.iter().enumerate() {
            let response = clickable(ui, rect, ("die", index), &format!("Die {}", index + 1), can_keep);
            if response.hovered() {
                hovered_die = Some(index);
            }
            if response.clicked() {
                action = Some(Action::Keep(index));
            }
        }
        if clickable(ui, places.roll, "roll", "Roll", state::can_roll(&state)).clicked() {
            action = Some(Action::Roll);
        }
        let mut hovered_row = None;
        for &(category, rect) in &places.rows {
            let response = clickable(ui, rect, category, category.name(), state::can_score(&state, category));
            if response.hovered() {
                hovered_row = Some(category);
            }
            if response.clicked() {
                action = Some(Action::Score(category));
            }
        }
        if ui.input(|input| input.pointer.any_pressed()) {
            self.focus = None;
        }
        self.animate(seconds, hovered_die);

        let painter = ui.painter().clone();
        ui::board_frame(&painter, board);
        self.draw_dice(&painter, &places, hovered_die);
        self.draw_roll(&painter, &places);
        self.draw_made(&painter, &places);
        self.draw_sheet(&painter, &places, total, hovered_row);

        // The line under the table, and the controls.
        let readout_y = board.bottom() + 10.0 + 10.0;
        let readout = ui::wrapped(&painter, pos2(column.left(), readout_y), &self.describe(), ui::regular(16.0), theme::MUTED, column.width());
        // Under the line, which can take two: the width above leaves room for that.
        let controls_y = (readout.bottom() + 3.0).max(readout_y + 24.0) + 14.0;
        let row = Rect::from_min_size(pos2(column.left(), controls_y), vec2(column.width(), 40.0));
        let mut buttons_left = row.right();
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)), |ui| {
            let response = ui::button(ui, "New game", Look::Plain, true);
            buttons_left = response.rect.left();
            if response.clicked() {
                action = Some(Action::NewGame);
            }
        });
        self.draw_keys(&painter, column.left(), row.center().y, buttons_left - 16.0);

        // The end of the game, over the empty tray so the finished sheet stays in view.
        if self.result_shown() {
            let badge = (total > state.best_before).then_some("New best");
            let lines = ["Your total".to_string()];
            let over = Rect::from_min_size(pos2(board.left(), board.top() + 11.0), vec2(board.width(), 186.0));
            let panel = ui::Panel { title: "Game over", lines: &lines, score: Some(total.to_string()), badge, buttons: &["New game"], ..ui::Panel::default() };
            if ui::result_panel_with(ui, over, &panel).clicked.is_some() {
                action = Some(Action::NewGame);
            }
        }

        if let Some(action) = action {
            self.act(action);
        }
        // Something moves, or a click just changed the game: draw again soon.
        if self.busy || self.state != state {
            ui.ctx().request_repaint();
        }
    }
}
