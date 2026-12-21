//! Nonogram on the screen: the clues, the grid, the clock and the buttons.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::time::Duration;

use kit::egui::{
    self, Align, Align2, Atom, Color32, CornerRadius, Event, Id, Key, Layout, Painter, PointerButton, Pos2, Rect, RichText, Sense,
    Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{Cell, Clue, DEFAULT_SIZE, GameState, KINDS, Kind, Mark, PictureColor, SIZES, Tool};
use crate::{Rules, state};

// The board's own colors, the same as in the web version's nonogram.css.
pub(crate) const EMPTY: Color32 = Color32::from_rgb(34, 55, 74);
const EMPTY_LIT: Color32 = Color32::from_rgb(43, 68, 89);
const INK: Color32 = theme::WHITE_PIECE;
pub(crate) const CROSS: Color32 = Color32::from_rgb(138, 162, 181);
const RULER: Color32 = Color32::from_rgb(74, 104, 128);
const CLUE: Color32 = Color32::from_rgb(227, 235, 240);
const CLUE_DONE: Color32 = Color32::from_rgb(95, 122, 143);

// Once it's solved, the filled squares join into the picture and take on its
// color, in a wave from the top left corner, and everything else fades away.
/// How long each square takes, and how much later each next diagonal starts.
const WAVE_SECONDS: f64 = 0.45;
const WAVE_STEP: f64 = 0.045;
const RULER_FADE: f64 = 0.3;
const CLUE_FADE: f64 = 0.2;
/// The picture appears first, then the result.
const RESULT_DELAY: f64 = 1.6;
const RESULT_FADE: f64 = 0.2;

fn best_key(size: usize) -> String {
    format!("nonogram.best.{size}")
}

fn picture_color(color: PictureColor) -> Color32 {
    match color {
        PictureColor::Red => theme::RED,
        PictureColor::Yellow => theme::YELLOW,
        PictureColor::Blue => theme::BLUE,
        PictureColor::Green => theme::GREEN,
        PictureColor::Purple => theme::PURPLE,
    }
}

fn other_tool(tool: Tool) -> Tool {
    if tool == Tool::Fill { Tool::Cross } else { Tool::Fill }
}

fn mark_name(mark: Mark) -> &'static str {
    match mark {
        Mark::Empty => "Empty",
        Mark::Filled => "Filled",
        Mark::Crossed => "Crossed out",
    }
}

/// What a stroke does, by the mark it gives.
fn stroke_verb(mark: Mark) -> &'static str {
    match mark {
        Mark::Empty => "Clearing",
        Mark::Filled => "Filling",
        Mark::Crossed => "Crossing out",
    }
}

/// The numbers to show for a clue: a 0 for a line with nothing filled.
fn numbers_of(clue: Option<&Clue>) -> Vec<usize> {
    match clue {
        Some(clue) if !clue.is_empty() => clue.clone(),
        _ => vec![0],
    }
}

/// value rounded to a whole pixel, halves always up.
fn px(value: f32) -> f32 {
    (value + 0.5).floor()
}

fn corners(nw: f32, ne: f32, sw: f32, se: f32) -> CornerRadius {
    let round = |radius: f32| radius.round().clamp(0.0, 255.0) as u8;
    CornerRadius { nw: round(nw), ne: round(ne), sw: round(sw), se: round(se) }
}

/// A line with round ends.
pub(crate) fn thick_line(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    painter.circle_filled(from, width / 2.0, color);
    painter.circle_filled(to, width / 2.0, color);
}

/// The X on a square that is crossed out: the web version's drawing on a 24 × 24 grid, in rect.
fn draw_cross(painter: &Painter, rect: Rect, color: Color32) {
    let k = rect.width() / 24.0;
    let at = |x: f32, y: f32| pos2(rect.left() + x * k, rect.top() + y * k);
    thick_line(painter, at(6.5, 6.5), at(17.5, 17.5), 2.6 * k, color);
    thick_line(painter, at(17.5, 6.5), at(6.5, 17.5), 2.6 * k, color);
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Cursor {
    pub cell: Cell,
    /// Moved there with the arrow keys, rather than pointed at with the mouse.
    pub keyboard: bool,
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The time, in seconds. The clock and the animations go by it.
    now: f64,
    /// What a plain click does.
    mode: Tool,
    cursor: Option<Cursor>,
    /// The mouse button that is down on the grid, if any.
    pressing: Option<PointerButton>,
    result_hidden: bool,
    /// Where the squares were drawn last time, and how far apart they are.
    squares: Rect,
    unit: f32,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best = SIZES
            .iter()
            .filter_map(|size| {
                let seconds = storage::get(&best_key(*size))?;
                (0..=i64::from(crate::model::MAX_SECONDS)).contains(&seconds).then_some((*size, seconds as u32))
            })
            .collect();
        let seed = new_seed(&mut random);
        App {
            state: state::start_game(&rules, DEFAULT_SIZE, Kind::Picture, seed, best, None),
            rules,
            random,
            now: 0.0,
            mode: Tool::Fill,
            cursor: None,
            pressing: None,
            result_hidden: false,
            squares: Rect::NOTHING,
            unit: 1.0,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    pub fn mode(&self) -> Tool {
        self.mode
    }

    pub fn cursor(&self) -> Option<Cursor> {
        self.cursor
    }

    /// The middle of a square on the screen, where it was drawn last time.
    pub fn cell_center(&self, cell: Cell) -> Pos2 {
        self.squares.min + vec2((cell.col as f32 + 0.5) * self.unit, (cell.row as f32 + 0.5) * self.unit)
    }

    /// A new puzzle. Picking the size or the kind it already has does nothing.
    pub fn choose(&mut self, size: Option<usize>, kind: Option<Kind>) {
        if size == Some(self.state.size) || kind == Some(self.state.kind) {
            return;
        }
        self.new_game(size.unwrap_or(self.state.size), kind.unwrap_or(self.state.kind));
    }

    pub fn new_game(&mut self, size: usize, kind: Kind) {
        if size != self.state.size {
            self.cursor = None;
        }
        let seed = new_seed(&mut self.random);
        self.state = state::new_game(&self.rules, &self.state, size, kind, seed);
        self.pressing = None;
        self.result_hidden = false;
    }

    fn press(&mut self, cell: Cell, tool: Tool) {
        self.state = state::press(&self.rules, &self.state, cell, tool, self.now);
    }

    fn release(&mut self) {
        let before = self.state.best.clone();
        self.state = state::release(&self.rules, &self.state, self.now);
        if self.state.best != before {
            for (size, seconds) in &self.state.best {
                storage::set(&best_key(*size), i64::from(*seconds));
            }
        }
    }

    pub fn is_over(&self) -> bool {
        state::is_over(&self.state)
    }

    pub fn result_visible(&self) -> bool {
        !self.result_hidden && self.state.ended_at.is_some_and(|ended| self.now - ended >= RESULT_DELAY)
    }

    fn seconds(&self) -> u32 {
        let started = self.state.started_at;
        state::seconds_between(started, self.state.ended_at.unwrap_or(self.now.max(started.unwrap_or(self.now))))
    }

    /// The square at pos, or the nearest one if pos is off the grid.
    fn cell_at(&self, pos: Pos2) -> Cell {
        let last = self.state.size as i32 - 1;
        let clamp = |value: f32| ((value / self.unit).floor() as i32).clamp(0, last);
        Cell { col: clamp(pos.x - self.squares.left()), row: clamp(pos.y - self.squares.top()) }
    }

    /// The square whose row and column light up: the stroke's, or the cursor's.
    fn lit(&self) -> Option<Cell> {
        if self.is_over() {
            return None;
        }
        match &self.state.stroke {
            Some(stroke) => Some(stroke.to),
            None => self.cursor.map(|cursor| cursor.cell),
        }
    }

    /// How far a square has turned into part of the picture, from 0 to 1.
    fn wave(&self, col: usize, row: usize) -> f32 {
        let Some(ended) = self.state.ended_at else { return 0.0 };
        theme::ease_in_out(((self.now - ended - (col + row) as f64 * WAVE_STEP) / WAVE_SECONDS) as f32)
    }

    // Input

    /// A left click fills, a right click crosses out (or the other way round,
    /// with Cross picked), and holding the button down paints a line.
    fn handle_mouse(&mut self, ui: &Ui) {
        let response = ui.interact(self.squares, ui.id().with("squares"), Sense::click_and_drag());
        let buttons = [PointerButton::Primary, PointerButton::Secondary];
        let (hover, latest, moved, pressed, released) = ui.input(|input| {
            let pointer = &input.pointer;
            (
                pointer.hover_pos(),
                pointer.latest_pos(),
                pointer.delta() != Vec2::ZERO,
                buttons.into_iter().find(|button| pointer.button_pressed(*button)),
                buttons.into_iter().filter(|button| pointer.button_released(*button)).collect::<Vec<_>>(),
            )
        });
        if let (Some(button), Some(pos)) = (pressed, latest)
            && self.pressing.is_none()
            && !self.is_over()
            && response.contains_pointer()
            && self.squares.contains(pos)
        {
            let cell = self.cell_at(pos);
            self.pressing = Some(button);
            self.cursor = Some(Cursor { cell, keyboard: false });
            self.press(cell, if button == PointerButton::Primary { self.mode } else { other_tool(self.mode) });
        }
        if self.pressing.is_some() {
            if let Some(pos) = latest {
                let cell = self.cell_at(pos);
                self.state = state::drag(&self.rules, &self.state, cell);
                self.cursor = Some(Cursor { cell, keyboard: false });
            }
        } else {
            let is_mouse = self.cursor.is_some_and(|cursor| !cursor.keyboard);
            match hover {
                Some(pos) if moved && self.squares.contains(pos) => self.cursor = Some(Cursor { cell: self.cell_at(pos), keyboard: false }),
                Some(_) if moved && is_mouse => self.cursor = None,
                None if is_mouse => self.cursor = None,
                _ => {}
            }
        }
        if let Some(button) = self.pressing
            && released.contains(&button)
        {
            self.pressing = None;
            self.release();
        }
    }

    /// Arrows move the cursor, Space or Enter fills, X crosses out, and
    /// Ctrl+Z (or Cmd+Z) undoes. A key held down marks only once.
    fn handle_keys(&mut self, ui: &Ui) {
        const KEYS: [Key; 8] = [Key::ArrowLeft, Key::ArrowRight, Key::ArrowUp, Key::ArrowDown, Key::Space, Key::Enter, Key::X, Key::Z];
        let keys = ui.input_mut(|input| {
            let mut keys = Vec::new();
            input.events.retain(|event| match event {
                Event::Key { key, pressed: true, repeat, modifiers, .. } if KEYS.contains(key) && !modifiers.alt => {
                    keys.push((*key, *repeat, modifiers.command || modifiers.ctrl || modifiers.mac_cmd));
                    false
                }
                _ => true,
            });
            keys
        });
        let last = self.state.size as i32 - 1;
        for (key, repeat, command) in keys {
            if command {
                if key == Key::Z {
                    self.state = state::undo(&self.state);
                }
                continue;
            }
            let here = self.cursor.map_or(Cell { col: 0, row: 0 }, |cursor| cursor.cell);
            let step = match key {
                Key::ArrowLeft => Some((-1, 0)),
                Key::ArrowRight => Some((1, 0)),
                Key::ArrowUp => Some((0, -1)),
                Key::ArrowDown => Some((0, 1)),
                _ => None,
            };
            if let Some((dx, dy)) = step {
                // The first arrow only puts the cursor in the top left corner.
                let cell = if self.cursor.is_some() { Cell { col: (here.col + dx).clamp(0, last), row: (here.row + dy).clamp(0, last) } } else { here };
                self.cursor = Some(Cursor { cell, keyboard: true });
            } else if key != Key::Z {
                if !self.is_over() && !repeat && self.pressing.is_none() {
                    self.press(here, if key == Key::X { Tool::Cross } else { Tool::Fill });
                    self.release();
                }
                self.cursor = Some(Cursor { cell: here, keyboard: true });
            }
        }
    }

    // Words

    fn summary(&self) -> String {
        match self.state.name {
            Some(name) => format!("Solved! It’s {name}."),
            None => "Solved! Every row and column fits its numbers.".into(),
        }
    }

    /// Such as "Row 3: 2 1, done.".
    fn about_line(&self, name: String, clue: Option<&Clue>, line: &[Mark]) -> String {
        let done = if (self.rules.line_done)(line, clue.map_or(&[], Vec::as_slice)) { ", done" } else { "" };
        let numbers: Vec<String> = numbers_of(clue).iter().map(usize::to_string).collect();
        format!("{name}: {}{done}.", numbers.join(" "))
    }

    /// The line under the grid: about a stroke, or the cursor's lines.
    pub fn describe(&self) -> String {
        let state = &self.state;
        if self.is_over() {
            return self.summary();
        }
        if let Some(stroke) = &state.stroke {
            let changes = stroke.before.iter().flatten().zip(state.grid.iter().flatten()).filter(|(before, after)| before != after).count();
            if changes > 1 {
                return format!("{} {}.", stroke_verb(stroke.mark), ui::count(changes, "square"));
            }
        }
        let Some(cursor) = self.cursor else {
            let (main, other) = if self.mode == Tool::Fill { ("fill", "cross it out") } else { ("cross out", "fill it") };
            return format!("Click to {main} a square, right-click to {other}. Drag to mark a line.");
        };
        let Cursor { cell, keyboard } = cursor;
        let (row, col) = (cell.row as usize, cell.col as usize);
        let mut parts = vec![
            self.about_line(format!("Row {}", row + 1), state.clues.rows.get(row), &(self.rules.row_of)(&state.grid, row)),
            self.about_line(format!("Column {}", col + 1), state.clues.columns.get(col), &(self.rules.column_of)(&state.grid, col)),
        ];
        if keyboard {
            parts.insert(0, format!("{} square.", mark_name((self.rules.cell_at)(&state.grid, cell))));
        }
        parts.join(" ")
    }

    // Drawing

    fn draw_board(&mut self, painter: &Painter, inner: Rect) {
        let rules = self.rules;
        let state = &self.state;
        let (size, grid) = (state.size, &state.grid);
        let over = self.is_over();
        let since = state.ended_at.map_or(0.0, |ended| self.now - ended);
        let rows: Vec<Option<&Clue>> = (0..size).map(|index| state.clues.rows.get(index)).collect();
        let columns: Vec<Option<&Clue>> = (0..size).map(|index| state.clues.columns.get(index)).collect();

        // The clues get a band on the top and the left, as wide as the longest
        // clue needs, in squares.
        let longest = rows.iter().chain(&columns).map(|clue| numbers_of(*clue).len()).max().unwrap_or(1);
        let band = 0.53 * longest as f32 + 0.4;
        let unit = inner.width() / (size as f32 + band);
        let (left, top) = (inner.left() + band * unit, inner.top() + band * unit);
        let pad = (unit * 0.06).max(1.0);
        let lit = self.lit();

        // The numbers of each line, muted once the line matches them.
        let font_size = (unit * 0.44).round().max(8.0);
        let font = ui::bold(font_size);
        let line_height = font_size * 1.2;
        let clue_fade = if over { (since / CLUE_FADE).min(1.0) as f32 } else { 0.0 };
        let clue_lit = theme::mix(theme::BOARD, theme::WHITE, 0.08);
        let clue_color = |clue: Option<&Clue>, line: &[Mark]| {
            let done = (rules.line_done)(line, clue.map_or(&[], Vec::as_slice));
            theme::mix(if done { CLUE_DONE } else { CLUE }, CLUE_DONE, clue_fade)
        };
        for (col, clue) in columns.iter().enumerate() {
            let box_rect = Rect::from_min_max(pos2(px(left + col as f32 * unit + pad), inner.top()), pos2(px(left + (col + 1) as f32 * unit - pad), px(top)));
            if lit.is_some_and(|cell| cell.col == col as i32) {
                painter.rect_filled(box_rect, (unit * 0.2).round(), clue_lit);
            }
            let color = clue_color(*clue, &(rules.column_of)(grid, col));
            let numbers = numbers_of(*clue);
            let bottom = top - unit * 0.18;
            for (index, number) in numbers.iter().enumerate() {
                let middle = bottom - (numbers.len() as f32 - index as f32 - 0.5) * line_height;
                painter.text(pos2(box_rect.center().x, px(middle)), Align2::CENTER_CENTER, number.to_string(), font.clone(), color);
            }
        }
        for (row, clue) in rows.iter().enumerate() {
            let box_rect = Rect::from_min_max(pos2(inner.left(), px(top + row as f32 * unit + pad)), pos2(px(left), px(top + (row + 1) as f32 * unit - pad)));
            if lit.is_some_and(|cell| cell.row == row as i32) {
                painter.rect_filled(box_rect, (unit * 0.2).round(), clue_lit);
            }
            let color = clue_color(*clue, &(rules.row_of)(grid, row));
            let galleys: Vec<_> = numbers_of(*clue).iter().map(|number| painter.layout_no_wrap(number.to_string(), font.clone(), color)).collect();
            let gap = font_size * 0.45;
            let width: f32 = galleys.iter().map(|galley| galley.size().x).sum::<f32>() + gap * (galleys.len() - 1) as f32;
            let mut x = left - unit * 0.25 - width;
            for galley in galleys {
                let galley_width = galley.size().x;
                painter.galley(pos2(px(x), box_rect.center().y - galley.size().y / 2.0), galley, color);
                x += galley_width + gap;
            }
        }

        // A thicker line every 5 squares, in the gap between them.
        let ruler = if over { theme::mix(theme::BOARD, RULER, 1.0 - (since / RULER_FADE).min(1.0) as f32) } else { RULER };
        let (right, bottom) = (px(left + size as f32 * unit), px(top + size as f32 * unit));
        for index in (5..size).step_by(5) {
            let y = px(top + index as f32 * unit) - 1.0;
            painter.rect_filled(Rect::from_min_max(pos2(px(left), y), pos2(right, y + 2.0)), 0.0, ruler);
            let x = px(left + index as f32 * unit) - 1.0;
            painter.rect_filled(Rect::from_min_max(pos2(x, px(top)), pos2(x + 2.0, bottom)), 0.0, ruler);
        }

        let is_filled = |col: usize, row: usize, dx: i32, dy: i32| {
            (rules.cell_at)(grid, Cell { col: col as i32 + dx, row: row as i32 + dy }) == Mark::Filled
        };
        let radius = unit * 0.14;
        let picture = picture_color(state.color);
        let keyboard = self.cursor.is_some_and(|cursor| cursor.keyboard) && state.stroke.is_none();
        let mut focus: Option<(Rect, CornerRadius)> = None;
        for row in 0..size {
            for col in 0..size {
                let (x0, y0) = (left + col as f32 * unit, top + row as f32 * unit);
                let cell = Cell { col: col as i32, row: row as i32 };
                let mark = (rules.cell_at)(grid, cell);
                let t = if over { self.wave(col, row) } else { 0.0 };
                let is_lit = lit.is_some_and(|lit| lit.col == cell.col || lit.row == cell.row);
                let here = lit == Some(cell);
                let (face, corner, fill) = if mark == Mark::Filled {
                    // A filled square reaches over to a filled neighbor, so runs
                    // show as bars with a thin seam between their squares.
                    let (up, down, west, east) = (is_filled(col, row, 0, -1), is_filled(col, row, 0, 1), is_filled(col, row, -1, 0), is_filled(col, row, 1, 0));
                    let inset = |joined: bool| (if joined { 0.5 } else { pad }) * (1.0 - t);
                    let face = Rect::from_min_max(
                        pos2(px(x0 + inset(west)), px(y0 + inset(up))),
                        pos2(px(x0 + unit - inset(east)), px(y0 + unit - inset(down))),
                    );
                    let r = radius * (1.0 - t);
                    let corner = |a: bool, b: bool| if a || b { 0.0 } else { r };
                    (face, corners(corner(up, west), corner(up, east), corner(down, west), corner(down, east)), theme::mix(INK, picture, t))
                } else {
                    if t >= 1.0 {
                        continue;
                    }
                    let mut face = Rect::from_min_max(pos2(px(x0 + pad), px(y0 + pad)), pos2(px(x0 + unit - pad), px(y0 + unit - pad)));
                    let mut r = radius;
                    let mut fill = if is_lit { EMPTY_LIT } else { EMPTY };
                    if t > 0.0 {
                        let scale = 1.0 - 0.6 * t;
                        face = Rect::from_center_size(face.center(), (face.size() * scale).max(Vec2::splat(1.0)));
                        r = radius * scale;
                        fill = theme::mix(fill, theme::BOARD, t);
                    }
                    (face, corners(r, r, r, r), fill)
                };
                painter.rect_filled(face, corner, fill);
                if mark == Mark::Crossed {
                    let shape = (face.width() * 0.7).round().max(4.0);
                    draw_cross(painter, Rect::from_center_size(face.center(), Vec2::splat(shape)), theme::mix(fill, CROSS, 1.0 - t));
                }
                if here && keyboard {
                    focus = Some((face, corner));
                } else if here {
                    let ring = if mark == Mark::Filled { theme::BLUE } else { theme::mix(fill, theme::WHITE, 0.55) };
                    painter.rect_stroke(face, corner, Stroke::new((unit * 0.06).round().max(2.0), ring), StrokeKind::Inside);
                }
            }
        }
        if let Some((face, corner)) = focus {
            let width = (unit * 0.08).round().max(2.0);
            let grow = (pad * 0.5).round().max(1.0) + width;
            let around = |radius: u8| if radius == 0 { 0.0 } else { f32::from(radius) + grow };
            let corner = corners(around(corner.nw), around(corner.ne), around(corner.sw), around(corner.se));
            painter.rect_stroke(face.expand(grow), corner, Stroke::new(width, theme::YELLOW), StrokeKind::Inside);
        }
        self.unit = unit;
        self.squares = Rect::from_min_max(pos2(px(left), px(top)), pos2(right, bottom));
    }

    /// Fill or Cross, with a filled square or an X before the label.
    fn tool_button(ui: &mut Ui, tool: Tool, selected: bool, enabled: bool) -> bool {
        let label = if tool == Tool::Fill { "Fill" } else { "Cross" };
        ui.add_enabled_ui(enabled, |ui| {
            ui.spacing_mut().button_padding.x = 12.0;
            ui.spacing_mut().icon_spacing = 5.0;
            let color = if selected { theme::ON_ACCENT } else { theme::TEXT };
            let id = Id::new(("nonogram tool", label));
            let mut button = egui::Button::new((Atom::custom(id, vec2(20.0, 20.0)), RichText::new(label).font(ui::bold(16.0)).color(color)))
                .min_size(vec2(40.0, 40.0));
            if selected {
                button = button.fill(theme::ACCENT).stroke(Stroke::new(1.0, theme::ACCENT));
            }
            let shown = button.atom_ui(ui);
            if let Some(rect) = shown.rect(id) {
                if tool == Tool::Fill {
                    let square = (20.0_f32 * 15.0 / 24.0).round();
                    ui.painter().rect_filled(Rect::from_center_size(rect.center(), Vec2::splat(square)), 2.0, color);
                } else {
                    draw_cross(ui.painter(), rect, color);
                }
            }
            shown.response.clicked()
        })
        .inner
    }

    fn draw_controls(&mut self, ui: &mut Ui, frame: Rect, y: f32) {
        let over = self.is_over();
        let width = frame.width().max(470.0);
        let left = frame.center().x - width / 2.0;
        let (size, kind) = (self.state.size, self.state.kind);
        let mut chosen: Option<(Option<usize>, Option<Kind>)> = None;
        let row = Rect::from_min_size(pos2(left, y), vec2(width, 40.0));
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            let sizes = ["5 × 5", "10 × 10"];
            if let Some(index) = ui::choice_row(ui, "Size", &sizes, SIZES.iter().position(|each| *each == size), true) {
                chosen = Some((Some(SIZES[index]), None));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if let Some(index) = ui::choice_row(ui, "Puzzle", &["Picture", "Random"], KINDS.iter().position(|each| *each == kind), true) {
                    chosen = Some((None, Some(KINDS[index])));
                }
            });
        });
        let row = Rect::from_min_size(pos2(left, y + 50.0), vec2(width, 40.0));
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 6.0;
            for tool in [Tool::Fill, Tool::Cross] {
                if Self::tool_button(ui, tool, self.mode == tool, !over) {
                    self.mode = tool;
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui::button(ui, "New game", Look::Plain, true).clicked() {
                    chosen = Some((None, None));
                }
                let has_marks = self.state.grid.iter().flatten().any(|mark| *mark != Mark::Empty);
                if ui::button(ui, "Clear", Look::Plain, !over && has_marks).clicked() {
                    self.state = state::clear(&self.state);
                }
                if ui::button(ui, "Undo", Look::Plain, !over && !self.state.past.is_empty()).clicked() {
                    self.state = state::undo(&self.state);
                }
            });
        });
        match chosen {
            Some((None, None)) => self.new_game(size, kind),
            Some((size, kind)) => self.choose(size, kind),
            None => {}
        }
    }

    fn draw_result(&mut self, ui: &mut Ui, frame: Rect) {
        let state = &self.state;
        let Some(ended) = state.ended_at else { return };
        let title = state.name.map_or("Solved!".to_owned(), |name| format!("It’s {name}!"));
        let lines = [if state.name.is_some() { "Solved in".to_owned() } else { format!("Random {0} × {0} puzzle, in", state.size) }];
        let seconds = state::seconds_between(state.started_at, ended);
        let badge = state.is_record.then_some("New best");
        let shown = theme::ease_out(((self.now - ended - RESULT_DELAY) / RESULT_FADE) as f32);
        let buttons = ["New game", "See picture"];
        // Fading in and rising into place.
        let clicked = ui
            .scope(|ui| {
                ui.set_opacity(shown);
                let panel = ui::Panel { title: &title, lines: &lines, score: Some(state::format_time(seconds)), badge, buttons: &buttons, ..ui::Panel::default() };
                ui::result_panel_with(ui, frame.translate(vec2(0.0, (8.0 * (1.0 - shown)).round())), &panel).clicked
            })
            .inner;
        match clicked {
            Some(0) => self.new_game(self.state.size, self.state.kind),
            Some(_) => self.result_hidden = true,
            None => {}
        }
    }
}

fn new_seed(random: &mut Random) -> u64 {
    (random.next_f64() * u32::MAX as f64) as u64
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        self.now = ui.input(|input| input.time);
        self.handle_keys(ui);

        // The board is square, as big as the header, the line under it and the buttons leave room for.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let top = area.top() + 66.0 + 14.0 + 10.0;
        let side = (area.bottom() - top - 10.0 - 58.0 - 96.0).min(area.width() - 20.0).clamp(160.0, 600.0).floor();
        let inner = Rect::from_min_size(pos2((area.center().x - side / 2.0).round(), top), vec2(side, side));
        let frame = inner.expand(10.0);

        let best = self.state.best.get(&self.state.size).map_or("–".to_owned(), |seconds| state::format_time(*seconds));
        let stats = [("Time", state::format_time(self.seconds())), ("Best", best)];
        ui::header(ui, Rect::from_min_max(pos2(frame.left(), area.top()), pos2(frame.right(), area.bottom())), "Nonogram", &stats);
        ui::board_frame(ui.painter(), inner);

        // The squares' place comes from the clues, so it is worked out while
        // drawing; the mouse goes by where they were drawn last time.
        self.handle_mouse(ui);
        self.draw_board(&ui.painter().with_clip_rect(frame), inner);

        ui::wrapped(ui.painter(), pos2(frame.left(), frame.bottom() + 10.0), &self.describe(), ui::regular(16.0), theme::MUTED, frame.width());
        self.draw_controls(ui, frame, frame.bottom() + 64.0);
        if self.result_visible() {
            self.draw_result(ui, frame);
        }

        // Wake up for the next tick of the clock, and while the picture and the result appear.
        if let (Some(started), None) = (self.state.started_at, self.state.ended_at) {
            let into_second = (self.now - started).rem_euclid(1.0);
            ui.ctx().request_repaint_after(Duration::from_secs_f64(1.0 - into_second));
        } else if let Some(ended) = self.state.ended_at
            && self.now - ended < RESULT_DELAY + RESULT_FADE
        {
            ui.ctx().request_repaint();
        }
    }
}
