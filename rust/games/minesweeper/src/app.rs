//! Minesweeper on the screen: the board, the numbers, the timer and the buttons.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::time::Duration;

use kit::egui::{
    Align, Align2, Color32, CornerRadius, Key, Layout, Modifiers, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui, UiBuilder, Vec2,
    pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{Cell, GameState, LEVELS, Level, Phase};
use crate::{Rules, state};

pub(crate) const COVERED: Color32 = Color32::from_rgb(76, 106, 132);
const COVERED_LIT: Color32 = Color32::from_rgb(98, 131, 160);
pub(crate) const REVEALED: Color32 = Color32::from_rgb(221, 229, 235);
const INK: Color32 = Color32::from_rgb(22, 36, 47);
pub(crate) const FLAG_WHITE: Color32 = Color32::from_rgb(242, 245, 247);
/// The classic colors, each number its own: 1 is blue, 2 green, 3 red and so on.
const NUMBER_COLORS: [Color32; 8] = [
    Color32::from_rgb(31, 95, 209),
    Color32::from_rgb(29, 125, 58),
    Color32::from_rgb(209, 45, 38),
    Color32::from_rgb(35, 48, 143),
    Color32::from_rgb(138, 31, 26),
    Color32::from_rgb(13, 125, 134),
    Color32::from_rgb(22, 36, 47),
    Color32::from_rgb(102, 115, 125),
];
/// How long the board stays in view after the game ends, before the result shows.
const RESULT_DELAY: f64 = 0.5;

fn best_key(level: &Level) -> String {
    format!("minesweeper.best.{}", level.id)
}

/// A line with round ends.
fn thick_line(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    painter.circle_filled(from, width / 2.0, color);
    painter.circle_filled(to, width / 2.0, color);
}

/// A point on the 24 × 24 grid the web version draws its pictures on, in rect.
fn grid(rect: Rect) -> impl Fn(f32, f32) -> Pos2 {
    move |x, y| pos2(rect.left() + x * rect.width() / 24.0, rect.top() + y * rect.height() / 24.0)
}

fn draw_flag(painter: &Painter, rect: Rect, is_wrong: bool) {
    let at = grid(rect);
    let k = rect.width() / 24.0;
    painter.rect_filled(Rect::from_min_max(at(10.25, 3.5), at(12.5, 17.5)), 0.0, FLAG_WHITE);
    let corner = (1.25 * k).round() as u8;
    painter.rect_filled(Rect::from_min_max(at(5.25, 17.0), at(18.0, 20.0)), CornerRadius { nw: corner, ne: corner, sw: 0, se: 0 }, FLAG_WHITE);
    painter.add(Shape::convex_polygon(vec![at(12.5, 3.5), at(20.5, 8.0), at(12.5, 12.5)], theme::RED, Stroke::NONE));
    if is_wrong {
        thick_line(painter, at(5.0, 5.0), at(19.0, 19.0), 2.5 * k, theme::YELLOW);
        thick_line(painter, at(19.0, 5.0), at(5.0, 19.0), 2.5 * k, theme::YELLOW);
    }
}

fn draw_mine(painter: &Painter, rect: Rect) {
    let at = grid(rect);
    let k = rect.width() / 24.0;
    for ((x1, y1), (x2, y2)) in [((12.0, 3.5), (12.0, 20.5)), ((3.5, 12.0), (20.5, 12.0)), ((6.0, 6.0), (18.0, 18.0)), ((18.0, 6.0), (6.0, 18.0))] {
        thick_line(painter, at(x1, y1), at(x2, y2), 2.2 * k, INK);
    }
    painter.circle_filled(at(12.0, 12.0), 5.75 * k, INK);
    painter.circle_filled(at(10.0, 10.0), 1.6 * k, theme::WHITE);
}

/// A raised square: lighter along its top edge, darker along its bottom.
fn draw_covered(painter: &Painter, rect: Rect, color: Color32, bevel: f32) {
    let radius = (rect.width() * 0.18).max(2.0);
    painter.rect_filled(rect, radius, theme::mix(color, Color32::WHITE, 0.14));
    painter.rect_filled(Rect::from_min_max(rect.min + vec2(0.0, bevel), rect.max), radius, theme::mix(color, Color32::BLACK, 0.16));
    painter.rect_filled(Rect::from_min_max(rect.min + vec2(0.0, bevel), rect.max - vec2(0.0, bevel)), radius, color);
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The time, in seconds. The timer and the result panel go by it.
    now: f64,
    /// The square the mouse or the keyboard points at.
    cursor: Option<Cell>,
    keyboard: bool,
    result_hidden: bool,
    board_rect: Rect,
    /// The distance from one square to the next.
    pitch: f32,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best = LEVELS
            .iter()
            .filter_map(|level| {
                let seconds = storage::get(&best_key(level))?;
                (0..=i64::from(crate::model::MAX_SECONDS)).contains(&seconds).then_some((level.id, seconds as u32))
            })
            .collect();
        let seed = new_seed(&mut random);
        App {
            rules,
            random,
            state: state::start_game(LEVELS[0], seed, best),
            now: 0.0,
            cursor: None,
            keyboard: false,
            result_hidden: false,
            board_rect: Rect::NOTHING,
            pitch: 1.0,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// The middle of a square on the screen, where it was drawn last time.
    pub fn cell_center(&self, cell: Cell) -> Pos2 {
        let gap = (self.pitch * 0.05).round().max(1.0);
        self.board_rect.min + vec2(cell.col as f32 * self.pitch, cell.row as f32 * self.pitch) + Vec2::splat((self.pitch - gap) / 2.0)
    }

    pub fn new_game(&mut self, level: Level) {
        if level != self.state.level {
            self.cursor = None;
        }
        let seed = new_seed(&mut self.random);
        self.state = state::new_game(&self.state, level, seed);
        self.result_hidden = false;
    }

    pub fn open(&mut self, cell: Cell) {
        let before = self.state.best.clone();
        self.state = state::open(&self.rules, &self.state, cell, self.now);
        if self.state.best != before {
            for level in &LEVELS {
                if let Some(seconds) = self.state.best.get(level.id) {
                    storage::set(&best_key(level), i64::from(*seconds));
                }
            }
        }
    }

    pub fn flag(&mut self, cell: Cell) {
        self.state = state::flag(&self.rules, &self.state, cell);
    }

    fn result_visible(&self) -> bool {
        state::is_over(&self.state) && !self.result_hidden && self.state.ended_at.is_some_and(|ended| self.now - ended >= RESULT_DELAY)
    }

    fn seconds(&self) -> u32 {
        let started = self.state.started_at;
        state::seconds_between(started, self.state.ended_at.unwrap_or(self.now.max(started.unwrap_or(self.now))))
    }

    fn cell_at(&self, pos: Pos2) -> Option<Cell> {
        if !self.board_rect.contains(pos) {
            return None;
        }
        let last = self.state.level.size - 1;
        let col = ((pos.x - self.board_rect.left()) / self.pitch) as usize;
        let row = ((pos.y - self.board_rect.top()) / self.pitch) as usize;
        Some(Cell { col: col.min(last), row: row.min(last) })
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let last = self.state.level.size - 1;
        for (key, (dx, dy)) in [(Key::ArrowLeft, (-1, 0)), (Key::ArrowRight, (1, 0)), (Key::ArrowUp, (0, -1)), (Key::ArrowDown, (0, 1))] {
            if pressed(key) {
                let step = |value: usize, by: i32| (value as i32 + by).clamp(0, last as i32) as usize;
                self.cursor = Some(match self.cursor {
                    Some(cell) => Cell { col: step(cell.col, dx), row: step(cell.row, dy) },
                    None => Cell { col: 0, row: 0 },
                });
                self.keyboard = true;
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            if let Some(cell) = self.cursor {
                self.open(cell);
            }
            self.cursor = Some(self.cursor.unwrap_or(Cell { col: 0, row: 0 }));
            self.keyboard = true;
        }
        if pressed(Key::F) {
            if let Some(cell) = self.cursor {
                self.flag(cell);
            }
            self.cursor = Some(self.cursor.unwrap_or(Cell { col: 0, row: 0 }));
            self.keyboard = true;
        }
    }

    /// Around a revealed number under the cursor: the covered squares it is about.
    fn near(&self) -> Vec<Cell> {
        let board = &self.state.board;
        let Some(cell) = self.cursor else { return Vec::new() };
        if state::is_over(&self.state) || !state::square_at(board, cell).is_some_and(|square| square.is_revealed) {
            return Vec::new();
        }
        (self.rules.neighbors_of)(cell, board.len())
            .into_iter()
            .filter(|neighbor| state::square_at(board, *neighbor).is_some_and(|square| !square.is_revealed && !square.is_flagged))
            .collect()
    }

    /// One line about the square under the cursor, or about the game.
    fn describe(&self) -> String {
        let board = &self.state.board;
        match self.state.phase {
            Phase::Won => return "Board cleared! Every mine is flagged.".into(),
            Phase::Lost => return "Boom! That was a mine.".into(),
            _ => {}
        }
        let Some((cell, square)) = self.cursor.and_then(|cell| Some((cell, state::square_at(board, cell)?))) else {
            return if self.state.phase == Phase::Ready { "Pick a square to start: it's never a mine." } else { "Right-click to flag a mine." }.into();
        };
        let place = if self.keyboard { format!("Row {}, column {}: ", cell.row + 1, cell.col + 1) } else { String::new() };
        let sentence = |text: &str| {
            if place.is_empty() {
                let mut chars = text.chars();
                chars.next().map(|first| first.to_uppercase().collect::<String>() + chars.as_str()).unwrap_or_default()
            } else {
                format!("{place}{text}")
            }
        };

        if square.is_flagged {
            let how = if self.keyboard { "Press F" } else { "Right-click" };
            return sentence(&format!("flagged. {how} to take the flag away."));
        }
        if !square.is_revealed {
            return if self.keyboard { format!("{place}covered. Enter digs, F flags.") } else { "Click to dig, right-click to flag.".into() };
        }
        let mines = (self.rules.count_mines_around)(board, cell);
        if mines == 0 {
            return sentence("no mines around.");
        }
        let neighbors: Vec<_> = (self.rules.neighbors_of)(cell, board.len()).into_iter().filter_map(|each| state::square_at(board, each)).collect();
        let flags = neighbors.iter().filter(|each| each.is_flagged).count();
        let is_done = neighbors.iter().all(|each| each.is_revealed || each.is_flagged);
        if flags != mines || is_done {
            return sentence(&format!("{} around, {flags} flagged.", ui::count(mines, "mine")));
        }
        let how = if self.keyboard { "press Enter" } else { "click" };
        sentence(&format!("{}, {}: {how} to reveal the rest.", ui::count(mines, "mine"), ui::count(flags, "flag")))
    }

    fn draw_squares(&self, painter: &Painter, gap: f32) {
        let board = &self.state.board;
        let size = self.state.level.size;
        let is_over = state::is_over(&self.state);
        let near = self.near();
        let square_size = self.pitch - gap;
        let bevel = (self.pitch * 0.04).round().max(1.0);
        let picture = square_size * 0.78;
        let face_at = |cell: Cell| {
            Rect::from_min_size(self.board_rect.min + vec2(cell.col as f32 * self.pitch, cell.row as f32 * self.pitch), Vec2::splat(square_size))
        };
        for (row, squares) in board.iter().enumerate().take(size) {
            for (col, square) in squares.iter().enumerate().take(size) {
                let cell = Cell { col, row };
                let face = face_at(cell);
                let shape_rect = Rect::from_center_size(face.center(), Vec2::splat(picture));
                if !square.is_revealed {
                    let pointed = !is_over && !self.keyboard && self.cursor == Some(cell);
                    draw_covered(painter, face, if pointed || near.contains(&cell) { COVERED_LIT } else { COVERED }, bevel);
                    if square.is_flagged {
                        // After a loss, a flag without a mine under it gets crossed out.
                        draw_flag(painter, shape_rect, self.state.phase == Phase::Lost && !square.is_mine);
                    }
                    continue;
                }
                let fill = if self.state.exploded.contains(&cell) { theme::RED } else { REVEALED };
                painter.rect_filled(face, (square_size * 0.1).max(1.0), fill);
                if square.is_mine {
                    draw_mine(painter, shape_rect);
                    continue;
                }
                let mines = (self.rules.count_mines_around)(board, cell);
                if mines > 0 {
                    let color = NUMBER_COLORS.get(mines - 1).copied().unwrap_or(INK);
                    painter.text(face.center(), Align2::CENTER_CENTER, mines.to_string(), ui::bold((self.pitch * 0.6).round()), color);
                }
            }
        }
        if self.keyboard
            && let Some(cell) = self.cursor
        {
            // A white ring in the gap around the square, so it shows on any square.
            let offset = (self.pitch * 0.02).round().max(1.0);
            let thickness = (self.pitch * 0.06).round().max(2.0);
            let ring = face_at(cell).expand(offset + thickness);
            ui::outline(painter, ring, square_size * 0.18 + offset + thickness, thickness, theme::WHITE);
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
        let level = self.state.level;
        let size = level.size;

        // Sizes: the board gets whatever room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let top = area.top() + 66.0 + 24.0;
        let side = (area.bottom() - top - 112.0).min(area.width() - 20.0).min(600.0).max(size as f32 * 8.0);
        self.pitch = (side / size as f32).floor();
        let gap = (self.pitch * 0.05).round().max(1.0);
        let width = self.pitch * size as f32 - gap;
        let board = Rect::from_min_size(pos2((area.center().x - width / 2.0).round(), top), vec2(width, width));
        self.board_rect = board;
        let frame = board.expand(10.0);

        let best = self.state.best.get(level.id).map_or("–".to_owned(), u32::to_string);
        let stats = [
            ("Mines", (self.rules.mines_left)(&self.state.board, level.mines).to_string()),
            ("Time", self.seconds().to_string()),
            ("Best", best),
        ];
        ui::header(ui, Rect::from_min_max(pos2(frame.left(), area.top()), pos2(frame.right(), area.bottom())), "Minesweeper", &stats);
        ui::board_frame(ui.painter(), board);

        // The mouse: a click digs, a right-click flags.
        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        match response.hover_pos() {
            Some(pos) if moved || !self.keyboard => {
                self.cursor = self.cell_at(pos);
                self.keyboard = false;
            }
            None if !self.keyboard => self.cursor = None,
            _ => {}
        }
        if let Some(cell) = response.interact_pointer_pos().and_then(|pos| self.cell_at(pos)) {
            if response.clicked() {
                (self.cursor, self.keyboard) = (Some(cell), false);
                self.open(cell);
            } else if response.secondary_clicked() {
                (self.cursor, self.keyboard) = (Some(cell), false);
                self.flag(cell);
            }
        }

        self.draw_squares(&ui.painter().with_clip_rect(frame), gap);

        // The line under the board, and the controls.
        ui.painter().text(pos2(frame.left(), frame.bottom() + 10.0), Align2::LEFT_TOP, self.describe(), ui::regular(16.0), theme::MUTED);
        let row = Rect::from_min_size(pos2(frame.left(), frame.bottom() + 42.0), vec2(frame.width(), 40.0));
        let mut chosen: Option<Level> = None;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.label(RichText::new("Level").font(ui::regular(16.0)).color(theme::MUTED));
            ui.spacing_mut().item_spacing.x = 6.0;
            for each in LEVELS {
                let look = if each == level { Look::Selected } else { Look::Plain };
                if ui::button(ui, each.name, look, true).clicked() {
                    chosen = Some(each);
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::button(ui, "New game", Look::Plain, true).clicked() {
                    chosen = Some(level);
                }
            });
        });

        // The end of the game.
        if self.result_visible() {
            let buttons = ["New game", "See board"];
            let clicked = if self.state.phase == Phase::Won {
                let seconds = state::seconds_between(self.state.started_at, self.state.ended_at.unwrap_or(self.now));
                let lines = [format!("All {} mines found in", level.mines)];
                let badge = self.state.is_record.then_some("New best");
                let score = Some(ui::count(seconds as usize, "second"));
                ui::result_panel_with(ui, board, &ui::Panel { title: "Board cleared!", lines: &lines, score, badge, buttons: &buttons, ..ui::Panel::default() })
            } else {
                let safe = size * size - level.mines;
                let revealed = self.state.board.iter().flatten().filter(|square| square.is_revealed && !square.is_mine).count();
                let note = format!("of {safe}");
                let lines = ["That was a mine.".to_owned()];
                let below = ["safe squares revealed".to_owned()];
                let score = Some(revealed.to_string());
                let panel = ui::Panel { title: "Boom!", lines: &lines, score, unit: Some(&note), lines_below: &below, buttons: &buttons, ..ui::Panel::default() };
                ui::result_panel_with(ui, board, &panel)
            }
            .clicked;
            match clicked {
                Some(0) => chosen = Some(level),
                Some(_) => self.result_hidden = true,
                None => {}
            }
        }
        if let Some(level) = chosen {
            self.new_game(level);
        }

        // Wake up for the next tick of the timer, and for the result panel.
        if let (Some(started), None) = (self.state.started_at, self.state.ended_at) {
            let into_second = (self.now - started).rem_euclid(1.0);
            ui.ctx().request_repaint_after(Duration::from_secs_f64(1.0 - into_second));
        } else if let Some(ended) = self.state.ended_at
            && self.now - ended < RESULT_DELAY
        {
            ui.ctx().request_repaint_after(Duration::from_secs_f64(RESULT_DELAY - (self.now - ended)));
        }
    }
}
