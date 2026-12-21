//! Lights Out on the screen: the board, the numbers, the buttons and the hint.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::{BTreeMap, HashMap};

use kit::egui::epaint::{Mesh, Shadow};
use kit::egui::{
    Align, Color32, Key, Layout, Modifiers, Painter, Pos2, Rect, RichText, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2,
    vec2,
};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{Board, Cell, DEFAULT_SIZE, GameState, Hint, SIZES};
use crate::{Rules, state};

/// How long a light takes to fade on or off.
const FADE_SECONDS: f32 = 0.18;
/// Space around each light inside its square of the board.
const GAP: f32 = 7.0;

// The lights' own colors, the same as in the web version.
const FACE: Color32 = Color32::from_rgb(29, 47, 61);
const FACE_EDGE: Color32 = Color32::from_rgb(46, 69, 87);
pub(crate) const BULB_OFF: Color32 = Color32::from_rgb(95, 122, 143);
pub(crate) const BULB_ON: Color32 = Color32::from_rgb(255, 251, 234);
const GLOW: [(f32, [u8; 3]); 4] = [(0.0, [255, 247, 214]), (0.38, [249, 212, 97]), (0.62, [244, 193, 61]), (1.0, [227, 162, 37])];
const HINT_ON_DARK: Color32 = Color32::from_rgb(125, 180, 255);
const HINT_ON_LIT: Color32 = Color32::from_rgb(13, 63, 134);

fn best_key(size: usize) -> String {
    format!("lightsout.best.{size}")
}

/// "1 press", "2 presses".
fn presses_text(presses: u32) -> String {
    format!("{presses} {}", if presses == 1 { "press" } else { "presses" })
}

/// The color of a lit light at t, from its middle (0) to its farthest corner (1).
fn gradient(t: f32) -> Color32 {
    for pair in GLOW.windows(2) {
        let ((start, low), (end, high)) = (pair[0], pair[1]);
        if t <= end {
            let low = Color32::from_rgb(low[0], low[1], low[2]);
            let high = Color32::from_rgb(high[0], high[1], high[2]);
            return theme::mix(low, high, ((t - start) / (end - start)).clamp(0.0, 1.0));
        }
    }
    let [r, g, b] = GLOW[3].1;
    Color32::from_rgb(r, g, b)
}

/// The outline of a rounded square, as points around it.
fn rounded_outline(rect: Rect, radius: f32) -> Vec<Pos2> {
    let corners = [
        (pos2(rect.right() - radius, rect.bottom() - radius), 0.0),
        (pos2(rect.left() + radius, rect.bottom() - radius), 0.5),
        (pos2(rect.left() + radius, rect.top() + radius), 1.0),
        (pos2(rect.right() - radius, rect.top() + radius), 1.5),
    ];
    let mut points = Vec::new();
    for (center, start) in corners {
        for step in 0..=8 {
            let angle = (start + step as f32 / 16.0) * std::f32::consts::PI;
            points.push(center + radius * vec2(angle.cos(), angle.sin()));
        }
    }
    points
}

/// A light that is on: a rounded square that glows from just above its middle.
fn glow_mesh(face: Rect, radius: f32, alpha: f32) -> Mesh {
    let center = pos2(face.center().x, face.top() + face.height() * 0.42);
    let far = (face.width() / 2.0).hypot(face.bottom() - center.y);
    let outline = rounded_outline(face, radius);
    const RINGS: u32 = 10;
    let mut mesh = Mesh::default();
    for point in &outline {
        let reach = *point - center;
        for ring in 0..=RINGS {
            let t = ring as f32 / RINGS as f32;
            mesh.colored_vertex(center + reach * t, gradient(reach.length() * t / far).gamma_multiply(alpha));
        }
    }
    let rays = outline.len() as u32;
    let per = RINGS + 1;
    for ray in 0..rays {
        let (a, b) = (ray * per, ((ray + 1) % rays) * per);
        for ring in 0..RINGS {
            mesh.add_triangle(a + ring, b + ring, a + ring + 1);
            mesh.add_triangle(b + ring, b + ring + 1, a + ring + 1);
        }
    }
    mesh
}

/// Something a button asks for, done once the frame is drawn.
type Action = Box<dyn FnOnce(&mut App)>;

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The cell the mouse or the keyboard points at.
    cursor: Option<Cell>,
    keyboard: bool,
    /// How brightly each light shines, from 0 to 1: lights fade on and off.
    glow: HashMap<Cell, f32>,
    over_for: f32,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best: BTreeMap<usize, u32> = SIZES
            .iter()
            .filter_map(|&size| storage::get(&best_key(size)).filter(|presses| *presses > 0).map(|presses| (size, presses as u32)))
            .collect();
        let board = state::create_puzzle(&rules, DEFAULT_SIZE, &mut || random.next_f64());
        App {
            rules,
            random,
            state: state::start_game(DEFAULT_SIZE, board, best),
            cursor: None,
            keyboard: false,
            glow: HashMap::new(),
            over_for: 0.0,
            board_rect: Rect::NOTHING,
        }
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// The middle of a cell on the screen.
    pub fn cell_center(&self, cell: Cell) -> Pos2 {
        let size = self.board_rect.width() / self.lines() as f32;
        self.board_rect.min + vec2((cell.col as f32 + 0.5) * size, (cell.row as f32 + 0.5) * size)
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    fn board(&self) -> &Board {
        &self.state.board
    }

    /// How many rows, and columns, the board has.
    fn lines(&self) -> usize {
        self.board().len().max(1)
    }

    pub fn new_game(&mut self, size: usize) {
        let random = &mut self.random;
        self.state = state::new_game(&self.rules, &self.state, size, &mut || random.next_f64());
    }

    pub fn hint(&mut self) {
        self.state = state::show_hint(&self.rules, &self.state);
    }

    fn restart(&mut self) {
        self.state = state::restart(&self.state);
    }

    pub fn press(&mut self, cell: Cell) {
        let before = self.state.best.clone();
        self.state = state::press_light(&self.rules, &self.state, cell);
        if self.state.best != before {
            for (size, presses) in &self.state.best {
                storage::set(&best_key(*size), i64::from(*presses));
            }
        }
    }

    fn clamp(&self, cell: Cell) -> Cell {
        let last = self.lines() as i32 - 1;
        Cell { col: cell.col.clamp(0, last), row: cell.row.clamp(0, last) }
    }

    fn middle(&self) -> Cell {
        let middle = (self.lines() / 2) as i32;
        Cell { col: middle, row: middle }
    }

    /// Where the cursor is. A new game can be smaller, so the keyboard's stays on the board.
    fn cursor_cell(&self) -> Option<Cell> {
        let cursor = self.cursor?;
        if self.keyboard {
            Some(self.clamp(cursor))
        } else {
            state::is_on_board(self.board(), cursor).then_some(cursor)
        }
    }

    fn is_over(&self) -> bool {
        (self.rules.is_solved)(self.board())
    }

    fn active_cell(&self) -> Option<Cell> {
        if self.is_over() { None } else { self.cursor_cell() }
    }

    fn lit(&self, cell: Cell) -> bool {
        state::is_on_board(self.board(), cell) && (self.rules.is_lit)(self.board(), cell)
    }

    /// What pressing cell would do, such as "turns 3 lights off and 2 on".
    fn describe_press(&self, cell: Cell) -> String {
        let cells = state::cells_switched_by(&self.rules, self.board(), cell);
        let lit = cells.iter().filter(|each| self.lit(**each)).count();
        let dark = cells.len() - lit;
        if lit == 0 {
            format!("turns {} on", ui::count(dark, "light"))
        } else if dark == 0 {
            format!("turns {} off", ui::count(lit, "light"))
        } else {
            format!("turns {} off and {dark} on", ui::count(lit, "light"))
        }
    }

    fn describe_hint(hint: &Hint) -> String {
        let marked = hint.cells.len();
        if marked == 0 {
            return "The hint found nothing to press.".into();
        }
        let lights = if marked == 1 { "the marked light".to_owned() } else { format!("the {marked} marked lights") };
        if hint.is_top_row {
            return format!("Only the bottom row is lit. Press {lights} in the top row, then ask for another hint.");
        }
        let order = if marked == 1 { "" } else { ", in any order," };
        format!("Press {lights}{order} to chase every light down to the bottom row.")
    }

    fn readout(&self, active: Option<Cell>) -> String {
        if self.is_over() {
            return "Every light is off.".into();
        }
        if let Some(cell) = active {
            let lit = if self.lit(cell) { "on" } else { "off" };
            let marked = self.state.hint.as_ref().is_some_and(|hint| hint.cells.contains(&cell));
            let mark = if marked { ", marked by the hint" } else { "" };
            return format!("Row {}, column {}: {lit}{mark}. A press {}.", cell.row + 1, cell.col + 1, self.describe_press(cell));
        }
        if let Some(hint) = &self.state.hint {
            return Self::describe_hint(hint);
        }
        "Switch every light off. A press switches a light and its neighbors.".into()
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, step) in [(Key::ArrowLeft, (-1, 0)), (Key::ArrowRight, (1, 0)), (Key::ArrowUp, (0, -1)), (Key::ArrowDown, (0, 1))] {
            if pressed(key) {
                self.cursor = Some(match self.cursor_cell() {
                    Some(cell) => self.clamp(Cell { col: cell.col + step.0, row: cell.row + step.1 }),
                    None => self.middle(),
                });
                self.keyboard = true;
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            match self.cursor_cell() {
                Some(cell) => self.press(cell),
                None => {
                    self.cursor = Some(self.middle());
                    self.keyboard = true;
                }
            }
        }
        if pressed(Key::H) && !self.is_over() {
            self.hint();
        }
        if pressed(Key::R) && self.state.presses > 0 {
            self.restart();
        }
        if pressed(Key::N) {
            self.new_game(self.state.size);
        }
    }

    /// Fades the lights toward on or off. Returns whether anything is still changing.
    fn animate(&mut self, seconds: f32) -> bool {
        let step = seconds / FADE_SECONDS;
        let mut glow = HashMap::new();
        let mut moving = false;
        for (row, lights) in self.board().iter().enumerate() {
            for col in 0..lights.len() {
                let cell = Cell { col: col as i32, row: row as i32 };
                let target = if (self.rules.is_lit)(self.board(), cell) { 1.0 } else { 0.0 };
                let now = self.glow.get(&cell).copied().unwrap_or(target);
                let next = if target > now { (now + step).min(target) } else { (now - step).max(target) };
                moving |= next != target;
                glow.insert(cell, next);
            }
        }
        self.glow = glow;
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };
        moving || (self.is_over() && self.over_for < 0.6)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_light(&self, painter: &Painter, face: Rect, lit: bool, glow: f32, target: bool, marked: bool, focused: bool) {
        let size = face.width();
        let radius = (size * 0.18).round();
        if glow > 0.0 {
            let blur = (size / 4.0).clamp(8.0, 22.0) as u8;
            let halo = Shadow { offset: [0, 0], blur, spread: 0, color: Color32::from_rgba_unmultiplied(244, 193, 61, (140.0 * glow) as u8) };
            painter.add(halo.as_shape(face, radius as u8));
        }
        painter.rect_filled(face, radius, FACE);
        ui::outline(painter, face, radius, 1.0, FACE_EDGE);
        if glow > 0.0 {
            painter.add(Shape::mesh(glow_mesh(face, radius, glow)));
            // A darker edge along the bottom.
            let bottom = Rect::from_min_max(pos2(face.left(), face.bottom() - 3.0), face.max);
            painter.with_clip_rect(bottom).rect_filled(face, radius, Color32::from_rgba_unmultiplied(168, 116, 0, (77.0 * glow) as u8));
        }
        if target {
            ui::outline(painter, face, radius, 3.0, Color32::from_white_alpha(217));
        }
        if focused {
            ui::outline(painter, face.expand(5.0), radius + 5.0, 3.0, theme::WHITE);
        }

        // The bulb: an empty ring when off, a filled, glowing disc when on.
        let center = face.center();
        let unit = size / 24.0;
        let bulb = 5.5 * unit;
        if glow > 0.0 {
            for (extra, alpha) in [(4.0, 40), (2.5, 80), (1.2, 140)] {
                painter.circle_filled(center, bulb + extra, Color32::from_white_alpha(alpha).gamma_multiply(glow));
            }
            painter.circle_filled(center, bulb, BULB_ON.gamma_multiply(glow));
        }
        painter.circle_stroke(center, bulb, Stroke::new(1.5 * unit, theme::mix(BULB_OFF, BULB_ON, glow)));
        if marked {
            let color = if lit { HINT_ON_LIT } else { HINT_ON_DARK };
            ui::dashed_circle(painter, center, 9.25 * unit, Stroke::new(2.0 * unit, color), 3.6 * unit, 2.2 * unit, true);
        }
    }
}

fn cell_at(board: Rect, lines: usize, pos: Pos2) -> Option<Cell> {
    if !board.contains(pos) {
        return None;
    }
    let size = board.width() / lines as f32;
    let last = lines as i32 - 1;
    Some(Cell { col: (((pos.x - board.left()) / size) as i32).min(last), row: (((pos.y - board.top()) / size) as i32).min(last) })
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        let moving = self.animate(seconds);
        self.handle_keys(ui);

        // Sizes: the board is square, and gets the room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let side = (area.height() - 264.0).min(area.width() - 20.0).clamp(120.0, 560.0);
        let column = Rect::from_min_size(pos2(area.center().x - side / 2.0 - 10.0, area.top()), vec2(side + 20.0, area.height()));

        let best = self.state.best.get(&self.state.size).map_or("–".to_owned(), u32::to_string);
        let stats = [
            ("Presses", self.state.presses.to_string()),
            ("Best", best),
            ("Lights on", (self.rules.count_lit)(self.board()).to_string()),
        ];
        let top = ui::header(ui, column, "Lights Out", &stats);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), vec2(side, side));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);
        let frame = board.expand(10.0);

        // The mouse.
        let lines = self.lines();
        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        match response.hover_pos() {
            Some(pos) if moved || !self.keyboard => {
                self.cursor = cell_at(board, lines, pos);
                self.keyboard = false;
            }
            None if !self.keyboard => self.cursor = None,
            _ => {}
        }
        if response.clicked()
            && let Some(cell) = response.interact_pointer_pos().and_then(|pos| cell_at(board, lines, pos))
        {
            self.press(cell);
        }

        // The lights.
        let over = self.is_over();
        let active = self.active_cell();
        let targets = active.map(|cell| state::cells_switched_by(&self.rules, self.board(), cell)).unwrap_or_default();
        let marked: Vec<Cell> = match &self.state.hint {
            Some(hint) if !over => hint.cells.clone(),
            _ => Vec::new(),
        };
        let painter = ui.painter().with_clip_rect(frame.expand(24.0));
        let size = side / lines as f32;
        for (row, lights) in self.board().iter().enumerate() {
            for col in 0..lights.len() {
                let cell = Cell { col: col as i32, row: row as i32 };
                let square = Rect::from_min_size(board.min + vec2(col as f32 * size, row as f32 * size), vec2(size, size));
                let lit = (self.rules.is_lit)(self.board(), cell);
                let glow = self.glow.get(&cell).copied().unwrap_or(if lit { 1.0 } else { 0.0 });
                let focused = self.keyboard && active == Some(cell);
                self.draw_light(&painter, square.shrink(GAP), lit, glow, targets.contains(&cell), marked.contains(&cell), focused);
            }
        }

        // The line under the board, and the controls.
        let readout = self.readout(active);
        ui::wrapped(ui.painter(), pos2(frame.left(), frame.bottom() + 12.0), &readout, ui::regular(16.0), theme::MUTED, frame.width());
        let sizes_row = Rect::from_min_size(pos2(frame.left(), frame.bottom() + 70.0), vec2(frame.width(), 40.0));
        let actions_row = sizes_row.translate(vec2(0.0, 52.0));
        let mut action: Option<Action> = None;
        let size_now = self.state.size;
        let presses = self.state.presses;
        ui.scope_builder(UiBuilder::new().max_rect(sizes_row).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.label(RichText::new("Size").font(ui::regular(16.0)).color(theme::MUTED));
            ui.add_space(4.0);
            for size in SIZES {
                let look = if size == size_now { Look::Selected } else { Look::Plain };
                if ui::button(ui, &format!("{size} × {size}"), look, true).clicked() {
                    action = Some(Box::new(move |app: &mut App| app.new_game(size)));
                }
            }
        });
        ui.scope_builder(UiBuilder::new().max_rect(actions_row).layout(Layout::left_to_right(Align::Center)), |ui| {
            if ui::button(ui, "Hint", Look::Plain, !over).clicked() {
                action = Some(Box::new(App::hint));
            }
            if ui::button(ui, "Restart", Look::Plain, presses > 0).clicked() {
                action = Some(Box::new(App::restart));
            }
            if ui::button(ui, "New game", Look::Plain, true).clicked() {
                action = Some(Box::new(move |app: &mut App| app.new_game(size_now)));
            }
        });

        // The end of the game.
        if over && self.over_for > 0.5 {
            let badge = self.state.is_record.then_some("New best");
            let lines = ["Every light is off.".to_owned()];
            if ui::result_panel(ui, board, "Lights out!", &lines, Some(presses_text(presses)), badge, "New game") {
                action = Some(Box::new(move |app: &mut App| app.new_game(size_now)));
            }
        }

        if let Some(action) = action {
            action(self);
        }
        if moving {
            ui.ctx().request_repaint();
        }
    }
}
