//! Doubles on the screen: the ladder, the board, the sliding tiles and the buttons.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::HashMap;

use kit::egui::{
    self, Align2, Color32, Event, Key, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, Ui, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{Board, Direction, GameState, SIZE, TARGET, Turn};
use crate::sprites::{self, Kind, Layout, Sprite};
use crate::{Rules, state};

const BEST_KEY: &str = "doubles.best";
/// How far the mouse has to move on the board to slide, in points.
const SWIPE_DISTANCE: f32 = 24.0;
/// The board is never wider than this, as on the web page.
const MAX_BOARD: f32 = 464.0;
const LADDER_HEIGHT: f32 = 34.0;

// How long things take, in seconds, as on the web page.
const SLIDE_SECONDS: f32 = 0.11;
const MERGE_DELAY: f32 = 0.09;
const MERGE_SECONDS: f32 = 0.21;
const ADD_DELAY: f32 = 0.11;
const ADD_SECONDS: f32 = 0.17;
const GONE_SECONDS: f32 = 0.32;
const NUDGE_SECONDS: f32 = 0.18;
const RESULT_DELAY: f32 = 0.5;

/// The empty squares, a little lighter than the board, with a shadow along the top.
const SQUARE: Color32 = Color32::from_rgb(32, 46, 56);
const SQUARE_SHADOW: Color32 = Color32::from_rgb(16, 26, 34);
const WHITE_TILE: Color32 = Color32::from_rgb(242, 245, 247);

/// The number's size for each count of digits, as a share of the board's width.
const DIGIT_SIZES: [f32; 7] = [0.11, 0.11, 0.095, 0.078, 0.062, 0.048, 0.048];

/// Something a button asks for, done once the frame is drawn.
type Action = Box<dyn FnOnce(&mut App)>;

/// The marks on the tiles, so that color is never the only cue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mark {
    Circle,
    Diamond,
    Triangle,
    Square,
    Plus,
    Star,
}

struct Band {
    color: Color32,
    ink: Color32,
    mark: Mark,
    /// How much of the color the lower number of the pair gets, mixed with white.
    lighter: f32,
}

/// The numbers come in bands of two, such as 8 and 16. Each band has its own
/// color and mark, and the higher number of the two shows its mark twice.
const BANDS: [Band; 6] = [
    Band { color: theme::BLUE, ink: theme::BLUE_INK, mark: Mark::Circle, lighter: 0.62 },
    Band { color: theme::GREEN, ink: theme::GREEN_INK, mark: Mark::Diamond, lighter: 0.62 },
    Band { color: theme::YELLOW, ink: theme::YELLOW_INK, mark: Mark::Triangle, lighter: 0.55 },
    Band { color: theme::RED, ink: theme::RED_INK, mark: Mark::Square, lighter: 0.62 },
    Band { color: theme::PURPLE, ink: theme::PURPLE_INK, mark: Mark::Plus, lighter: 0.62 },
    Band { color: WHITE_TILE, ink: theme::YELLOW_INK, mark: Mark::Star, lighter: 1.0 },
];

/// How a tile with a number looks.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Face {
    pub fill: Color32,
    pub ink: Color32,
    pub mark: Mark,
    pub marks: usize,
    /// The white tiles' yellow rim.
    pub rim: bool,
}

pub fn face_of(value: u32) -> Face {
    let power = if value == 0 { 0 } else { f64::from(value).log2().round() as u32 };
    let band = if power >= 1 { &BANDS[((power - 1) / 2).min(BANDS.len() as u32 - 1) as usize] } else { &BANDS[0] };
    let marks = if power >= 1 && power % 2 == 0 { 2 } else { 1 };
    let fill = if marks == 2 { band.color } else { theme::mix(theme::WHITE, band.color, band.lighter) };
    Face { fill, ink: band.ink, mark: band.mark, marks, rim: band.mark == Mark::Star }
}

fn load_best() -> u32 {
    storage::get(BEST_KEY).filter(|&best| best > 0).map_or(0, |best| best.min(i64::from(u32::MAX)) as u32)
}

fn count_tiles(board: &Board) -> usize {
    board.iter().flatten().filter(|&&value| value > 0).count()
}

fn swipe_direction(delta: Vec2) -> Option<Direction> {
    if delta.x.abs().max(delta.y.abs()) < SWIPE_DISTANCE {
        return None;
    }
    Some(if delta.x.abs() > delta.y.abs() {
        if delta.x > 0.0 { Direction::Right } else { Direction::Left }
    } else if delta.y > 0.0 {
        Direction::Down
    } else {
        Direction::Up
    })
}

/// The arrow keys, and W A S D by their place on the keyboard, so they work on any layout.
fn direction_of(key: Key, physical_key: Option<Key>) -> Option<Direction> {
    match key {
        Key::ArrowLeft => return Some(Direction::Left),
        Key::ArrowRight => return Some(Direction::Right),
        Key::ArrowUp => return Some(Direction::Up),
        Key::ArrowDown => return Some(Direction::Down),
        _ => {}
    }
    match physical_key.unwrap_or(key) {
        Key::W => Some(Direction::Up),
        Key::A => Some(Direction::Left),
        Key::S => Some(Direction::Down),
        Key::D => Some(Direction::Right),
        _ => None,
    }
}

fn step_of(direction: Direction) -> Vec2 {
    match direction {
        Direction::Left => vec2(-1.0, 0.0),
        Direction::Right => vec2(1.0, 0.0),
        Direction::Up => vec2(0.0, -1.0),
        Direction::Down => vec2(0.0, 1.0),
    }
}

/// A mark drawn in rect, from points in a 24 by 24 box like the web page's.
fn draw_mark(painter: &Painter, mark: Mark, color: Color32, rect: Rect) {
    let scale = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * scale;
    let polygon = |points: &[(f32, f32)]| {
        painter.add(Shape::convex_polygon(points.iter().map(|&(x, y)| at(x, y)).collect(), color, Stroke::NONE));
    };
    match mark {
        Mark::Circle => {
            painter.circle_filled(at(12.0, 12.0), 6.5 * scale, color);
        }
        Mark::Diamond => polygon(&[(12.0, 3.5), (20.5, 12.0), (12.0, 20.5), (3.5, 12.0)]),
        Mark::Triangle => polygon(&[(12.0, 4.5), (20.5, 19.0), (3.5, 19.0)]),
        Mark::Square => {
            painter.rect_filled(Rect::from_min_max(at(5.5, 5.5), at(18.5, 18.5)), 0.0, color);
        }
        Mark::Plus => {
            painter.rect_filled(Rect::from_min_max(at(9.5, 4.0), at(14.5, 20.0)), 0.0, color);
            painter.rect_filled(Rect::from_min_max(at(4.0, 9.5), at(20.0, 14.5)), 0.0, color);
        }
        Mark::Star => {
            // Not convex, so a middle and five points. The middle is a little
            // bigger than it has to be, so no seam shows where they meet.
            const TIPS: [(f32, f32); 5] = [(12.0, 2.8), (21.3, 9.5), (17.8, 20.3), (6.2, 20.3), (2.7, 9.5)];
            const INNER: [(f32, f32); 5] = [(14.8, 8.8), (16.4, 13.9), (12.0, 17.0), (7.6, 13.9), (9.2, 8.8)];
            let middle = INNER.map(|(x, y)| (12.0 + (x - 12.0) * 1.1, 12.5 + (y - 12.5) * 1.1));
            polygon(&middle);
            for index in 0..5 {
                polygon(&[INNER[(index + 4) % 5], TIPS[index], INNER[index]]);
            }
        }
    }
}

/// A tile's number with its color and marks.
fn draw_face(painter: &Painter, value: u32, face: Rect, font_size: f32, marks: bool) {
    let style = face_of(value);
    let radius = (face.width() * 0.18).round();
    painter.rect_filled(face, radius, style.fill);
    if style.rim {
        ui::outline(painter, face, radius, (face.width() * 0.035).round().max(2.0), theme::YELLOW);
    }
    if marks {
        let size = (face.height() * 0.17).round();
        let mut x = face.left() + face.width() * 0.09;
        for _ in 0..style.marks {
            draw_mark(painter, style.mark, style.ink, Rect::from_min_size(pos2(x, face.top() + face.height() * 0.09), vec2(size, size)));
            x += size + face.width() * 0.04;
        }
    }
    if font_size >= 1.0 {
        painter.text(face.center(), Align2::CENTER_CENTER, value.to_string(), ui::bold(font_size), theme::TEXT);
    }
}

/// A button with an arrow on it, laid out like the arrow keys. Returns whether it was clicked.
fn arrow_button(ui: &mut Ui, rect: Rect, direction: Direction, enabled: bool) -> bool {
    let response = ui.put(rect, |ui: &mut Ui| ui.add_enabled(enabled, egui::Button::new("")));
    let label = format!("Slide {}", direction.name());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &label));
    let color = if enabled { theme::TEXT } else { theme::CONTROL_EDGE };
    let angle = match direction {
        Direction::Up => 0.0f32,
        Direction::Right => 90.0,
        Direction::Down => 180.0,
        Direction::Left => 270.0,
    }
    .to_radians();
    let center = rect.center();
    let points: Vec<Pos2> = [(5.5f32, 15.5f32), (12.0, 9.0), (18.5, 15.5)]
        .iter()
        .map(|&(x, y)| {
            let (x, y) = ((x - 12.0) * 22.0 / 24.0, (y - 12.0) * 22.0 / 24.0);
            center + vec2(x * angle.cos() - y * angle.sin(), x * angle.sin() + y * angle.cos())
        })
        .collect();
    let painter = ui.painter();
    painter.add(Shape::line(points.clone(), Stroke::new(3.0, color)));
    for point in points {
        painter.circle_filled(point, 1.5, color);
    }
    response.clicked()
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The tiles on the screen, which follow the boards from turn to turn.
    layout: Layout,
    shown_turn: Turn,
    shown_round: u32,
    /// Where each tile started its slide, in columns (x) and rows (y).
    starts: HashMap<u32, Vec2>,
    /// Seconds since the tiles last changed.
    age: f32,
    /// The way the board nudges after an arrow that changed nothing, and for how long it has.
    nudge: Option<(Direction, f32)>,
    /// Where a drag on the board began, until it makes its move.
    swipe: Option<Pos2>,
    result_for: f32,
    board_rect: Rect,
    panel_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let board = state::create_board(&rules, &mut || random.next_f64());
        let state = state::start_game(board, load_best(), 0);
        App {
            rules,
            random,
            layout: sprites::fresh_layout(&state.present.board, 0),
            shown_turn: state.present.clone(),
            shown_round: state.round,
            state,
            starts: HashMap::new(),
            age: 0.0,
            nudge: None,
            swipe: None,
            result_for: 0.0,
            board_rect: Rect::NOTHING,
            panel_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// The tiles as they are drawn.
    pub fn layout(&self) -> &Layout {
        &self.layout
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// The middle of a square on the screen.
    pub fn center_of(&self, row: usize, col: usize) -> Pos2 {
        let cell = self.board_rect.width() / SIZE as f32;
        self.board_rect.min + vec2((col as f32 + 0.5) * cell, (row as f32 + 0.5) * cell)
    }

    /// Starts a game on this board instead of a random one, as for tests.
    pub fn start_with(&mut self, board: Board) {
        self.state = state::start_game(board, self.state.best, self.state.round + 1);
    }

    pub fn slide(&mut self, direction: Direction) {
        if self.is_over() || self.is_waiting() {
            return;
        }
        let best = self.state.best;
        let random = &mut self.random;
        self.state = state::move_tiles(&self.rules, &self.state, direction, &mut || random.next_f64());
        if self.state.blocked.is_some() {
            self.nudge = Some((direction, 0.0));
        }
        if self.state.best != best {
            storage::set(BEST_KEY, i64::from(self.state.best));
        }
    }

    pub fn undo(&mut self) {
        self.state = state::undo(&self.rules, &self.state);
    }

    pub fn keep_going(&mut self) {
        self.state = state::keep_going(&self.state);
    }

    pub fn new_game(&mut self) {
        let random = &mut self.random;
        self.state = state::new_game(&self.rules, &self.state, &mut || random.next_f64());
    }

    fn is_over(&self) -> bool {
        state::is_over(&self.rules, &self.state)
    }

    fn is_waiting(&self) -> bool {
        state::is_waiting(&self.rules, &self.state)
    }

    /// What just happened, for the line under the board.
    pub fn readout(&self) -> String {
        let state = &self.state;
        let present = &state.present;
        if self.is_over() {
            return "No moves left.".to_owned();
        }
        if let Some(direction) = state.blocked {
            return format!("Nothing can slide {}.", direction.name());
        }
        if state.undone {
            return "You took back the last move.".to_owned();
        }
        let (Some(direction), Some(previous)) = (present.direction, &state.previous) else {
            return "Slide the tiles with the arrow keys. Equal tiles join up.".to_owned();
        };
        let points = present.score.saturating_sub(previous.score);
        let joins = count_tiles(&previous.board) as i64 - count_tiles(&present.board) as i64 + i64::from(present.added.is_some());
        match joins {
            ..=0 => format!("Slid {}.", direction.name()),
            1 => format!("Slid {}: one pair joined, +{}.", direction.name(), ui::thousands(points)),
            _ => format!("Slid {}: {joins} pairs joined, +{}.", direction.name(), ui::thousands(points)),
        }
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let events = ui.input(|input| input.events.clone());
        let on_control = ui.memory(|memory| memory.focused().is_some());
        for event in events {
            let Event::Key { key, physical_key, pressed: true, repeat: false, modifiers } = event else { continue };
            let place = physical_key.unwrap_or(key);
            let command = modifiers.command || modifiers.ctrl || modifiers.mac_cmd;
            if (place == Key::Z && command && !modifiers.shift) || (place == Key::U && !command && !modifiers.alt) {
                self.undo();
            } else if command || modifiers.alt {
                continue;
            } else if let Some(direction) = direction_of(key, physical_key) {
                self.slide(direction);
            } else if key == Key::Enter && !on_control {
                if self.is_over() {
                    self.new_game();
                } else if self.is_waiting() {
                    self.keep_going();
                }
            }
        }
    }

    /// One drag across the board is one move, however far it goes.
    fn handle_drag(&mut self, ui: &Ui, response: &Response) {
        if response.drag_started() {
            let origin = ui.input(|input| input.pointer.press_origin());
            self.swipe = origin.filter(|pos| !self.panel_rect.contains(*pos));
        }
        if response.dragged()
            && let (Some(start), Some(now)) = (self.swipe, response.interact_pointer_pos())
            && let Some(direction) = swipe_direction(now - start)
        {
            self.swipe = None;
            self.slide(direction);
        }
        if response.drag_stopped() {
            self.swipe = None;
        }
    }

    /// Where a tile is drawn now, in columns (x) and rows (y).
    fn position(&self, sprite: &Sprite) -> Vec2 {
        let end = vec2(sprite.col as f32, sprite.row as f32);
        let start = self.starts.get(&sprite.key).copied().unwrap_or(end);
        start + (end - start) * theme::ease_out_cubic((self.age / SLIDE_SECONDS).min(1.0))
    }

    /// Follows the tiles to the present turn: a move slides them, anything else just redraws them.
    fn sync_layout(&mut self) {
        let state = &self.state;
        let present = &state.present;
        if state.round != self.shown_round {
            self.layout = sprites::fresh_layout(&present.board, self.layout.next_key);
            self.starts.clear();
        } else if *present != self.shown_turn {
            let now: HashMap<u32, Vec2> = self.layout.sprites.iter().map(|sprite| (sprite.key, self.position(sprite))).collect();
            self.layout = match present.direction {
                Some(direction) if state.previous.as_ref() == Some(&self.shown_turn) => {
                    sprites::move_layout(&self.layout, &present.board, direction, present.added)
                }
                _ => sprites::match_layout(&self.layout, &present.board),
            };
            self.starts = self.layout.sprites.iter().filter_map(|sprite| Some((sprite.key, *now.get(&sprite.key)?))).collect();
        } else {
            return;
        }
        self.shown_turn = present.clone();
        self.shown_round = state.round;
        self.age = 0.0;
    }

    /// How big a tile is drawn now: new ones pop up, merged ones bounce.
    fn scale_of(&self, sprite: &Sprite) -> f32 {
        match sprite.kind {
            Kind::Merged => {
                let t = (self.age - MERGE_DELAY) / MERGE_SECONDS;
                if t < 0.0 {
                    0.0
                } else if t < 0.6 {
                    0.6 + 0.52 * theme::ease_out_cubic(t / 0.6)
                } else {
                    1.12 - 0.12 * theme::ease_out_cubic(((t - 0.6) / 0.4).min(1.0))
                }
            }
            Kind::Added => theme::ease_out_cubic(((self.age - ADD_DELAY) / ADD_SECONDS).clamp(0.0, 1.0)),
            Kind::Gone => {
                if self.age < GONE_SECONDS {
                    1.0
                } else {
                    0.0
                }
            }
            Kind::Still | Kind::Slid => 1.0,
        }
    }

    fn nudge_offset(&self, width: f32) -> Vec2 {
        let Some((direction, age)) = self.nudge else { return Vec2::ZERO };
        let amount = (std::f32::consts::PI * theme::ease_out_cubic((age / NUDGE_SECONDS).min(1.0))).sin() * 0.015 * width;
        (step_of(direction) * amount).round()
    }

    fn draw_board(&self, painter: &Painter, board: Rect) {
        let side = board.width();
        let cell = side / SIZE as f32;
        let pad = side * 0.015;
        let shadow = (side * 0.007).round().max(2.0);
        for row in 0..SIZE {
            for col in 0..SIZE {
                let slot = Rect::from_min_size(board.min + vec2(col as f32 * cell + pad, row as f32 * cell + pad), Vec2::splat(cell - 2.0 * pad));
                let radius = (slot.width() * 0.18).round();
                painter.rect_filled(slot, radius, SQUARE_SHADOW);
                painter.rect_filled(Rect::from_min_max(slot.min + vec2(0.0, shadow), slot.max), radius, SQUARE);
            }
        }
        // Tiles that met slide under the one they made; the new one comes out on top.
        let mut order: Vec<&Sprite> = self.layout.sprites.iter().collect();
        order.sort_by_key(|sprite| match sprite.kind {
            Kind::Gone => 0,
            Kind::Merged => 2,
            _ => 1,
        });
        for sprite in order {
            let scale = self.scale_of(sprite);
            if scale <= 0.0 {
                continue;
            }
            let at = self.position(sprite);
            let center = board.min + (at + vec2(0.5, 0.5)) * cell;
            let face = Rect::from_center_size(center, Vec2::splat((cell - 2.0 * pad) * scale));
            let digits = sprite.value.to_string().len().min(DIGIT_SIZES.len() - 1);
            draw_face(painter, sprite.value, face, (DIGIT_SIZES[digits] * side * scale).round(), true);
        }
    }

    /// The way from 2 to the target, lit up as far as the highest tile.
    fn draw_ladder(&self, ui: &Ui, rect: Rect, highest: u32) {
        let mut rungs: Vec<u32> = (1..=TARGET.ilog2()).map(|power| 1 << power).collect();
        if highest > TARGET {
            rungs.push(highest);
        }
        let gap = 6.0;
        let count = rungs.len() as f32;
        let width = (rect.width() - gap * (count - 1.0)) / count;
        let mut size = (rect.width() * 0.032).round().clamp(9.0, 14.0);
        let widest = rungs.iter().map(u32::to_string).max_by_key(String::len).unwrap_or_default();
        while size > 8.0 && ui::text_width(ui, &widest, ui::bold(size)) > width - 4.0 {
            size -= 1.0;
        }
        let painter = ui.painter();
        for (index, &value) in rungs.iter().enumerate() {
            let rung = Rect::from_min_size(pos2((rect.left() + index as f32 * (width + gap)).round(), rect.top()), vec2(width.round(), rect.height()));
            if value == highest {
                ui::outline(painter, rung.expand(4.0), 12.0, 2.0, theme::TEXT);
            }
            if value <= highest {
                draw_face(painter, value, rung, size, false);
                continue;
            }
            let color = if value == TARGET { theme::ACCENT } else { theme::CONTROL_EDGE };
            ui::outline(painter, rung, 8.0, 2.0, color);
            let text = if value == TARGET { theme::ACCENT } else { theme::MUTED };
            painter.text(rung.center(), Align2::CENTER_CENTER, value.to_string(), ui::bold(size), text);
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);

        // Sizes: the board gets whatever room the header, the ladder and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let ladder_top = area.top() + 66.0 + 6.0;
        let board_top = ladder_top + LADDER_HEIGHT + 24.0;
        let mut side = (area.width() - 20.0).min(area.bottom() - board_top - 10.0 - 48.0 - 88.0).min(MAX_BOARD).floor();
        side = (side - side % SIZE as f32).max(120.0);
        let column = Rect::from_min_size(pos2(area.center().x - side / 2.0 - 10.0, area.top()), vec2(side + 20.0, area.height()));
        let board = Rect::from_min_size(pos2(column.left() + 10.0, board_top), Vec2::splat(side));
        self.board_rect = board;

        // The keyboard and the mouse.
        self.handle_keys(ui);
        let response = ui.interact(board, ui.id().with("board"), Sense::drag());
        self.handle_drag(ui, &response);

        // Time goes by.
        self.sync_layout();
        self.age += seconds;
        self.nudge = self.nudge.map(|(direction, age)| (direction, age + seconds)).filter(|(_, age)| *age < NUDGE_SECONDS);
        let over = self.is_over();
        let waiting = self.is_waiting();
        self.result_for = if over || waiting { self.result_for + seconds } else { 0.0 };

        // The numbers, the ladder and the board.
        let state = &self.state;
        let stats = [("Score", ui::thousands(state.present.score)), ("Best", ui::thousands(state.best))];
        ui::header(ui, column, "Doubles", &stats);
        let highest = (self.rules.highest_tile)(&state.present.board);
        self.draw_ladder(ui, Rect::from_min_size(pos2(column.left(), ladder_top), vec2(column.width(), LADDER_HEIGHT)), highest);
        ui::board_frame(ui.painter(), board);
        self.draw_board(&ui.painter().with_clip_rect(board), board.translate(self.nudge_offset(side)));

        // The line under the board, and the controls.
        ui.painter().text(pos2(column.left(), board.bottom() + 22.0), Align2::LEFT_TOP, self.readout(), ui::regular(16.0), theme::MUTED);
        let top = board.bottom() + 58.0;
        let mut action: Option<Action> = None;
        let playing = !over && !waiting;
        for (direction, x, y) in [
            (Direction::Up, 52.0, 0.0),
            (Direction::Left, 0.0, 44.0),
            (Direction::Down, 52.0, 44.0),
            (Direction::Right, 104.0, 44.0),
        ] {
            let rect = Rect::from_min_size(pos2(column.left() + x, top + y), vec2(48.0, 40.0));
            if arrow_button(ui, rect, direction, playing) {
                action = Some(Box::new(move |app: &mut App| app.slide(direction)));
            }
        }
        let has_previous = self.state.previous.is_some();
        let undo_rect = Rect::from_min_size(pos2(column.right() - 128.0, top), vec2(128.0, 40.0));
        if ui.put(undo_rect, |ui: &mut Ui| ui::button(ui, "Undo", Look::Plain, has_previous)).clicked() {
            action = Some(Box::new(App::undo));
        }
        let new_rect = undo_rect.translate(vec2(0.0, 48.0));
        if ui.put(new_rect, |ui: &mut Ui| ui::button(ui, "New game", Look::Plain, true)).clicked() {
            action = Some(Box::new(App::new_game));
        }

        // The end of the game, or the target made.
        self.panel_rect = Rect::NOTHING;
        if self.result_for > RESULT_DELAY {
            let state = &self.state;
            let score = ui::thousands(state.present.score);
            if over {
                let line = if state::made_target(&self.rules, state) {
                    format!("You made {}!", ui::thousands(highest))
                } else {
                    format!("Highest tile: {}", ui::thousands(highest))
                };
                let badge = state::is_record(state).then_some("New best");
                let buttons: &[&str] = if has_previous { &["Undo", "New game"] } else { &["New game"] };
                let lines = [line];
                let panel =
                    ui::Panel { title: "No moves left", lines: &lines, score: Some(score), badge, buttons, primary: buttons.len() - 1, ..ui::Panel::default() };
                let shown = ui::result_panel_with(ui, board, &panel);
                self.panel_rect = shown.rect;
                match shown.clicked.map(|index| buttons[index]) {
                    Some("Undo") => action = Some(Box::new(App::undo)),
                    Some(_) => action = Some(Box::new(App::new_game)),
                    None => {}
                }
            } else {
                let title = format!("You made {}!", ui::thousands(TARGET));
                let line = format!("Keep going for {}, or start over.", ui::thousands(TARGET * 2));
                let lines = [line];
                let panel = ui::Panel { title: &title, lines: &lines, score: Some(score), buttons: &["New game", "Keep going"], primary: 1, ..ui::Panel::default() };
                let shown = ui::result_panel_with(ui, board, &panel);
                self.panel_rect = shown.rect;
                match shown.clicked {
                    Some(0) => action = Some(Box::new(App::new_game)),
                    Some(_) => action = Some(Box::new(App::keep_going)),
                    None => {}
                }
            }
        }

        let acted = action.is_some();
        if let Some(action) = action {
            action(self);
        }
        let moving = self.age < GONE_SECONDS + 0.05 || self.nudge.is_some() || ((over || waiting) && self.result_for <= RESULT_DELAY + 0.1);
        if acted || moving {
            ui.ctx().request_repaint();
        }
    }
}
