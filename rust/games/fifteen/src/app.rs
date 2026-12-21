//! The 15 Puzzle on the screen: the tiles, the numbers, the buttons and the sliding.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::{BTreeMap, HashMap, HashSet};

use kit::egui::{
    Align, Align2, Color32, Key, Layout, Modifiers, Painter, Pos2, Rect, RichText, Sense, Ui, UiBuilder, Vec2, pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{Cell, Direction, GameState, SIZES, Tiles};
use crate::{Rules, state};

/// Each tile has the color of the row it belongs in, so you can see where it goes.
const ROW_COLORS: [Color32; 4] = [theme::RED, theme::YELLOW, theme::BLUE, theme::GREEN];
const ARROWS: [(Key, Direction); 4] = [
    (Key::ArrowLeft, Direction { row: 0, col: -1 }),
    (Key::ArrowRight, Direction { row: 0, col: 1 }),
    (Key::ArrowUp, Direction { row: -1, col: 0 }),
    (Key::ArrowDown, Direction { row: 1, col: 0 }),
];
const DEFAULT_SIZE: usize = 4;
/// How long a tile takes to slide to its new place.
const SLIDE_SECONDS: f32 = 0.13;
/// The board is never wider than this, as on the web page.
const MAX_BOARD: f32 = 512.0;

/// Something a button does, once the drawing is done.
type Action = Box<dyn FnOnce(&mut App)>;

fn best_key(size: usize) -> String {
    format!("fifteen.best.{size}")
}

fn load_best() -> BTreeMap<usize, u32> {
    SIZES
        .iter()
        .filter_map(|&size| storage::get(&best_key(size)).filter(|&moves| moves > 0).map(|moves| (size, moves as u32)))
        .collect()
}

/// The tiles that a move slides.
struct Move {
    /// The numbers on the tiles that move, nearest the gap first.
    tiles: Vec<u8>,
    /// Which way they go, or None if they jump further than one place.
    way: Option<&'static str>,
}

fn way_between(start: Cell, end: Cell) -> Option<&'static str> {
    let rows = end.row - start.row;
    let cols = end.col - start.col;
    if rows.abs() + cols.abs() != 1 {
        return None;
    }
    Some(match (rows, cols) {
        (-1, _) => "up",
        (1, _) => "down",
        (_, -1) => "left",
        _ => "right",
    })
}

fn describe_move(move_: &Move, done: bool) -> String {
    let tiles: Vec<String> = move_.tiles.iter().map(u8::to_string).collect();
    let names = match tiles.as_slice() {
        [one] => format!("Tile {one}"),
        [rest @ .., last] => format!("Tiles {} and {last}", rest.join(", ")),
        [] => String::new(),
    };
    let verb = match (done, move_.way.is_some(), tiles.len() == 1) {
        (true, true, _) => "slid",
        (true, false, _) => "jumped",
        (false, true, true) => "slides",
        (false, true, false) => "slide",
        (false, false, true) => "jumps",
        (false, false, false) => "jump",
    };
    match move_.way {
        Some(way) => format!("{names} {verb} {way}."),
        None => format!("{names} {verb} into the gap."),
    }
}

fn scaled(color: Color32, amount: f32) -> Color32 {
    let channel = |value: u8| (value as f32 * amount).round().min(255.0) as u8;
    Color32::from_rgb(channel(color.r()), channel(color.g()), channel(color.b()))
}

/// Where a tile is drawn while it slides from start to end, in columns (x) and rows (y).
struct Slide {
    start: Vec2,
    end: Vec2,
    progress: f32,
}

impl Slide {
    fn new(start: Vec2, end: Vec2) -> Self {
        Slide { start, end, progress: if start == end { 1.0 } else { 0.0 } }
    }

    fn at(&self) -> Vec2 {
        // Fast at first, then gently into place, like the web version's slide.
        let t = 1.0 - (1.0 - self.progress).powi(3);
        self.start + (self.end - self.start) * t
    }
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// Seconds since the game opened. The timer counts on this clock.
    clock: f64,
    /// The place under the mouse. Tiles move away under it, so what it would
    /// do always follows from the current tiles.
    hovered: Option<usize>,
    /// Where the mouse was last seen over the board.
    pointer: Option<Pos2>,
    slides: HashMap<u8, Slide>,
    slides_size: usize,
    solved_for: f32,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let tiles = state::create_tiles(&rules, DEFAULT_SIZE, &mut || random.next_f64());
        let state = state::start_game(&rules, DEFAULT_SIZE, tiles, load_best());
        App {
            rules,
            random,
            state,
            clock: 0.0,
            hovered: None,
            pointer: None,
            slides: HashMap::new(),
            slides_size: DEFAULT_SIZE,
            solved_for: 0.0,
            board_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// The middle of the place index on the screen.
    pub fn center_of(&self, index: usize) -> Pos2 {
        let size = self.state.size;
        let cell = self.board_rect.width() / size as f32;
        self.board_rect.min + vec2(((index % size) as f32 + 0.5) * cell, ((index / size) as f32 + 0.5) * cell)
    }

    /// Starts a game with these tiles instead of shuffled ones, as for tests.
    pub fn start_with(&mut self, size: usize, tiles: Tiles) {
        self.state = state::new_game(&self.rules, &self.state, size, tiles);
    }

    pub fn new_game(&mut self, size: usize) {
        let random = &mut self.random;
        let tiles = state::create_tiles(&self.rules, size, &mut || random.next_f64());
        self.state = state::new_game(&self.rules, &self.state, size, tiles);
    }

    fn restart(&mut self) {
        self.state = state::restart(&self.rules, &self.state);
    }

    /// A click on the tile at index, or an arrow key that picked it.
    pub fn slide(&mut self, index: usize) {
        let before = self.state.best.clone();
        self.state = state::slide(&self.rules, &self.state, index, self.clock);
        if self.state.best != before {
            for (size, moves) in &self.state.best {
                storage::set(&best_key(*size), i64::from(*moves));
            }
        }
    }

    fn is_over(&self) -> bool {
        self.state.solved_at.is_some()
    }

    fn timer_running(&self) -> bool {
        self.state.started_at.is_some() && !self.is_over()
    }

    fn seconds(&self) -> u32 {
        let Some(started) = self.state.started_at else { return 0 };
        (self.state.solved_at.unwrap_or(self.clock) - started).max(0.0) as u32
    }

    /// The tiles that are somewhere else in after than in before, nearest the gap first.
    fn find_move(&self, before: &[u8], after: &[u8]) -> Option<Move> {
        let size = self.state.size;
        let gap = (self.rules.find_gap)(before) as i64;
        let place = |tiles: &[u8], number: u8| tiles.iter().position(|&tile| tile == number);
        let mut moved: Vec<u8> =
            before.iter().enumerate().filter(|(index, tile)| **tile != 0 && after.get(*index) != Some(tile)).map(|(_, tile)| *tile).collect();
        moved.sort_by_key(|&tile| (place(before, tile).unwrap_or(0) as i64 - gap).abs());
        let first = *moved.first()?;
        let start = (self.rules.cell_of)(place(before, first)?, size);
        let way = place(after, first).and_then(|end| way_between(start, (self.rules.cell_of)(end, size)));
        Some(Move { tiles: moved, way })
    }

    /// The line under the board: what the tile under the mouse would do, or what the last move did.
    pub fn readout(&self) -> String {
        let tiles = &self.state.tiles;
        let last_move = || self.state.previous.as_ref().and_then(|previous| self.find_move(previous, tiles));
        match self.pointed_tile() {
            Some(index) => match self.find_move(tiles, &(self.rules.slide_line)(tiles.clone(), index, self.state.size)) {
                Some(found) => describe_move(&found, false),
                None => format!("Tile {} can’t reach the gap.", tiles[index]),
            },
            None => match last_move() {
                Some(found) => describe_move(&found, true),
                None => "Click a tile or press an arrow key to slide it.".to_owned(),
            },
        }
    }

    /// The index of the tile under the mouse, if it's a tile and the game is on.
    fn pointed_tile(&self) -> Option<usize> {
        let hovered = self.hovered?;
        let tiles = &self.state.tiles;
        if self.is_over() || hovered >= tiles.len() || hovered == (self.rules.find_gap)(tiles) {
            return None;
        }
        Some(hovered)
    }

    fn index_at(&self, pos: Pos2) -> Option<usize> {
        let board = self.board_rect;
        if !board.contains(pos) {
            return None;
        }
        let size = self.state.size;
        let col = (((pos.x - board.left()) / board.width() * size as f32) as usize).min(size - 1);
        let row = (((pos.y - board.top()) / board.height() * size as f32) as usize).min(size - 1);
        Some(row * size + col)
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, direction) in ARROWS {
            if pressed(key) {
                self.hovered = None;
                let tiles = &self.state.tiles;
                if let Some(index) = (self.rules.tile_for_arrow)(tiles, direction, self.state.size)
                    && index < tiles.len()
                {
                    self.slide(index);
                }
            }
        }
        if pressed(Key::N) {
            self.new_game(self.state.size);
        }
        if pressed(Key::R) && self.state.moves > 0 {
            self.restart();
        }
    }

    /// Where each tile belongs on the board, in columns (x) and rows (y). The gap has none.
    fn targets(&self) -> Vec<(u8, Vec2)> {
        let tiles = &self.state.tiles;
        let size = self.state.size;
        let gap = (self.rules.find_gap)(tiles);
        (0..(size * size) as u8)
            .filter_map(|number| {
                let index = tiles.iter().position(|&tile| tile == number)?;
                if index == gap {
                    return None;
                }
                let cell = (self.rules.cell_of)(index, size);
                Some((number, vec2(cell.col as f32, cell.row as f32)))
            })
            .collect()
    }

    /// Moves the tiles toward their places. Returns whether any is still moving.
    fn animate(&mut self, seconds: f32) -> bool {
        if self.state.size != self.slides_size {
            // A new size gets new tiles, which don't slide in from old places.
            self.slides.clear();
            self.slides_size = self.state.size;
        }
        let mut moving = false;
        let mut slides = HashMap::new();
        for (number, end) in self.targets() {
            let slide = match self.slides.remove(&number) {
                None => Slide::new(end, end),
                Some(old) if old.end != end => Slide::new(old.at(), end),
                Some(mut old) => {
                    old.progress = (old.progress + seconds / SLIDE_SECONDS).min(1.0);
                    old
                }
            };
            moving |= slide.progress < 1.0;
            slides.insert(number, slide);
        }
        self.slides = slides;
        moving
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tile(&self, painter: &Painter, board: Rect, cell: f32, pad: f32, number: u8, at: Vec2, selected: bool) {
        let size = self.state.size;
        let count = size * size;
        // The color of the row the tile belongs in, worked out with your cell_of.
        let home = (self.rules.cell_of)((number as usize + count - 1) % count, size);
        let mut fill = usize::try_from(home.row).ok().and_then(|row| ROW_COLORS.get(row)).copied().unwrap_or(ROW_COLORS[0]);
        if selected {
            fill = scaled(fill, 1.08);
        }
        let face = Rect::from_min_size(board.min + at * cell + vec2(pad, pad), Vec2::splat(cell - 2.0 * pad));
        let radius = face.width() * 0.14;
        let shadow = (cell * 0.03).max(2.0);
        painter.rect_filled(face, radius, scaled(fill, 0.82));
        painter.rect_filled(Rect::from_min_size(face.min, face.size() - vec2(0.0, shadow)), radius, fill);
        if selected {
            ui::outline(painter, face, radius, 3.0, theme::WHITE);
        }
        painter.text(face.center(), Align2::CENTER_CENTER, number.to_string(), ui::bold((cell * 0.42).round()), theme::TEXT);
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.clock += f64::from(seconds);
        self.handle_keys(ui);

        // Sizes: the board gets whatever room the header and the controls leave.
        let size = self.state.size;
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let mut side = (area.width() - 20.0).min(area.height() - 66.0 - 24.0 - 100.0).clamp(120.0, MAX_BOARD).floor();
        side -= side % size as f32;
        let column = Rect::from_min_size(pos2(area.center().x - side / 2.0 - 10.0, area.top()), vec2(side + 20.0, area.height()));
        let best = self.state.best.get(&size).map_or("–".to_owned(), u32::to_string);
        let stats = [("Moves", self.state.moves.to_string()), ("Time", (self.rules.format_time)(self.seconds())), ("Best", best)];
        let top = ui::header(ui, column, &format!("{} Puzzle", size * size - 1), &stats);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), Vec2::splat(side));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);

        // The mouse.
        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        let pointer = response.hover_pos();
        if pointer != self.pointer {
            // Only a moving mouse points somewhere new: after an arrow key, nothing is pointed at.
            self.pointer = pointer;
            self.hovered = pointer.and_then(|pos| self.index_at(pos));
        }
        if response.clicked()
            && let Some(index) = response.interact_pointer_pos().and_then(|pos| self.index_at(pos))
        {
            self.slide(index);
        }
        let moving = self.animate(seconds);
        self.solved_for = if self.is_over() { self.solved_for + seconds } else { 0.0 };

        // The tiles, and the ones the mouse would move lit up.
        let tiles = self.state.tiles.clone();
        let pointed = self.pointed_tile();
        let preview = pointed.and_then(|index| self.find_move(&tiles, &(self.rules.slide_line)(tiles.clone(), index, size)));
        let selected: HashSet<u8> = preview.as_ref().map(|found| found.tiles.iter().copied().collect()).unwrap_or_default();
        let cell = side / size as f32;
        let pad = cell * 0.032;
        let painter = ui.painter().with_clip_rect(board);
        for index in 0..size * size {
            let min = board.min + vec2((index % size) as f32 * cell + pad, (index / size) as f32 * cell + pad);
            let slot = Rect::from_min_size(min, Vec2::splat(cell - 2.0 * pad));
            painter.rect_filled(slot, slot.width() * 0.14, theme::BOARD_LINE);
        }
        let mut numbers: Vec<&u8> = self.slides.keys().collect();
        numbers.sort();
        for number in numbers {
            self.draw_tile(&painter, board, cell, pad, *number, self.slides[number].at(), selected.contains(number));
        }

        // The line under the board, and the controls.
        ui.painter().text(pos2(column.left(), board.bottom() + 20.0), Align2::LEFT_TOP, self.readout(), ui::regular(16.0), theme::MUTED);

        let row = Rect::from_min_size(pos2(column.left(), board.bottom() + 52.0), vec2(column.width(), 40.0));
        let mut action: Option<Action> = None;
        let has_moves = self.state.moves > 0;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.label(RichText::new("Size").font(ui::regular(16.0)).color(theme::MUTED));
            ui.spacing_mut().item_spacing.x = 6.0;
            for each in SIZES {
                let look = if each == size { Look::Selected } else { Look::Plain };
                if ui::button(ui, &format!("{each} × {each}"), look, true).clicked() && each != size {
                    action = Some(Box::new(move |app: &mut App| app.new_game(each)));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui::button(ui, "New game", Look::Plain, true).clicked() {
                    action = Some(Box::new(move |app: &mut App| app.new_game(size)));
                }
                if ui::button(ui, "Restart", Look::Plain, has_moves).clicked() {
                    action = Some(Box::new(App::restart));
                }
            });
        });

        // The end of the game.
        if self.is_over() && self.solved_for > 0.5 {
            let lines = [format!("Your time: {}", (self.rules.format_time)(self.seconds()))];
            let notes = if self.state.started_solved { vec!["It started out solved, so it".to_owned(), "doesn’t count for Best.".to_owned()] } else { Vec::new() };
            let badge = self.state.is_record.then_some("New best");
            let score = Some(ui::count(self.state.moves as usize, "move"));
            let panel = ui::Panel { title: "Solved!", lines: &lines, score, badge, notes: &notes, buttons: &["New game"], ..ui::Panel::default() };
            if ui::result_panel_with(ui, board, &panel).clicked.is_some() {
                action = Some(Box::new(move |app: &mut App| app.new_game(size)));
            }
        }

        if let Some(action) = action {
            action(self);
            ui.ctx().request_repaint();
        }
        if moving || self.timer_running() || (self.is_over() && self.solved_for < 0.6) {
            ui.ctx().request_repaint();
        }
    }
}
