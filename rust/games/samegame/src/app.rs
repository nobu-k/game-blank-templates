//! SameGame on the screen: the board, the numbers, the buttons and the animations.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::{HashMap, HashSet};

use kit::egui::{Align, Key, Layout, Modifiers, Painter, Rect, RichText, Sense, Ui, UiBuilder, Vec2, pos2, vec2};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{Board, COLOR_COUNTS, COLS, Cell, GameState, ROWS, Tile};
use crate::{Rules, state};

const NAMES: [&str; 5] = ["red", "yellow", "blue", "green", "purple"];

/// Something a button asks for, done once the frame is drawn.
type Action = Box<dyn FnOnce(&mut App)>;
const POP_SECONDS: f32 = 0.18;

fn best_key(colors: u8) -> String {
    format!("samegame.best.{colors}")
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The cell the mouse or the keyboard points at.
    cursor: Option<Cell>,
    keyboard: bool,
    /// Where each tile is drawn, in cells. They glide toward their real place.
    positions: HashMap<u32, Vec2>,
    tiles: HashMap<u32, Tile>,
    /// Removed tiles, shrinking away: the tile, where it was, and for how long.
    popping: Vec<(Tile, Vec2, f32)>,
    over_for: f32,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best = COLOR_COUNTS.iter().map(|&colors| (colors, storage::get(&best_key(colors)).unwrap_or(0) as u32)).collect();
        let board = state::create_board(&rules, 4, &mut random);
        App {
            rules,
            random,
            state: state::start_game(4, board, best),
            cursor: None,
            keyboard: false,
            positions: HashMap::new(),
            tiles: HashMap::new(),
            popping: Vec::new(),
            over_for: 0.0,
            board_rect: Rect::NOTHING,
        }
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// The middle of a cell on the screen.
    pub fn cell_center(&self, cell: Cell) -> kit::egui::Pos2 {
        let size = self.board_rect.width() / COLS as f32;
        pos2(self.board_rect.left() + (cell.col as f32 + 0.5) * size, self.board_rect.bottom() - (cell.row as f32 + 0.5) * size)
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    fn board(&self) -> &Board {
        &self.state.present.board
    }

    pub fn new_game(&mut self, colors: u8) {
        self.state = state::new_game(&self.rules, &self.state, colors, &mut self.random);
    }

    fn undo(&mut self) {
        self.state = (self.rules.undo)(self.state.clone());
    }

    fn restart(&mut self) {
        self.state = state::restart(&self.state);
    }

    pub fn remove(&mut self, cell: Cell) {
        let before = self.state.best.clone();
        self.state = state::remove(&self.rules, &self.state, cell);
        if self.state.best != before {
            for (colors, score) in &self.state.best {
                storage::set(&best_key(*colors), i64::from(*score));
            }
        }
    }

    fn active_cell(&self) -> Option<Cell> {
        let cursor = self.cursor?;
        Some(if self.keyboard { (self.rules.clamp_cell)(self.board(), cursor) } else { cursor })
    }

    fn selection(&self) -> Vec<Tile> {
        self.active_cell().map(|cell| (self.rules.group_at)(self.board(), cell)).unwrap_or_default()
    }

    fn is_over(&self) -> bool {
        !(self.rules.has_moves)(self.board())
    }

    fn describe(&self, group: &[Tile]) -> String {
        let Some(first) = group.first() else { return "Pick two or more matching tiles that touch.".into() };
        let name = NAMES[first.color as usize % NAMES.len()];
        if !(self.rules.is_removable)(group) {
            return format!("A single {name} tile can't be removed.");
        }
        let points = (self.rules.group_score)(group.len()) as usize;
        format!("{}, {}", ui::count(group.len(), &format!("{name} tile")), ui::count(points, "point"))
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, step) in [(Key::ArrowLeft, (-1, 0)), (Key::ArrowRight, (1, 0)), (Key::ArrowUp, (0, 1)), (Key::ArrowDown, (0, -1))] {
            if pressed(key) {
                let start = self.active_cell().map(|cell| (self.rules.clamp_cell)(self.board(), cell));
                let next = match start {
                    Some(cell) => Cell { col: cell.col + step.0, row: cell.row + step.1 },
                    None => Cell { col: 0, row: 0 },
                };
                self.cursor = Some((self.rules.clamp_cell)(self.board(), next));
                self.keyboard = true;
            }
        }
        if (pressed(Key::Enter) || pressed(Key::Space))
            && let Some(cell) = self.active_cell()
        {
            self.remove(cell);
        }
        if pressed(Key::U) || ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.undo();
        }
        if pressed(Key::N) {
            self.new_game(self.state.colors);
        }
        if pressed(Key::R) {
            self.restart();
        }
    }

    /// Moves the tiles toward their places and shrinks the removed ones. Returns
    /// whether anything is still moving.
    fn animate(&mut self, seconds: f32) -> bool {
        let mut alive = HashMap::new();
        for (col, column) in self.board().iter().enumerate() {
            for (row, tile) in column.iter().enumerate() {
                alive.insert(tile.id, (*tile, vec2(col as f32, row as f32)));
            }
        }
        let gone: Vec<u32> = self.positions.keys().filter(|id| !alive.contains_key(id)).copied().collect();
        for id in gone {
            if let (Some(position), Some(tile)) = (self.positions.remove(&id), self.tiles.get(&id)) {
                self.popping.push((*tile, position, 0.0));
            }
        }
        for pop in &mut self.popping {
            pop.2 += seconds;
        }
        self.popping.retain(|pop| pop.2 < POP_SECONDS);

        let ease = (seconds * 16.0).min(1.0);
        let mut moving = !self.popping.is_empty();
        for (id, (_, target)) in &alive {
            // Tiles that weren't there before, after an undo, drop in from above.
            let position = self.positions.entry(*id).or_insert(*target + vec2(0.0, ROWS as f32 * 0.6));
            *position += (*target - *position) * ease;
            if (*target - *position).length() < 0.002 {
                *position = *target;
            } else {
                moving = true;
            }
        }
        self.tiles = alive.into_iter().map(|(id, (tile, _))| (id, tile)).collect();
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };
        moving || (self.is_over() && self.over_for < 0.6)
    }

    #[allow(clippy::too_many_arguments)]
    fn draw_tile(&self, painter: &Painter, board: Rect, cell: f32, tile: Tile, at: Vec2, scale: f32, selected: bool, focused: bool) {
        let (fill, ink) = theme::PIECES[tile.color as usize % theme::PIECES.len()];
        let size = (cell - 4.0) * scale;
        let center = pos2(board.left() + (at.x + 0.5) * cell, board.bottom() - (at.y + 0.5) * cell);
        let face = Rect::from_center_size(center, vec2(size, size));
        let radius = (size * 0.22).max(2.0);
        painter.rect_filled(face, radius, fill);
        if selected {
            ui::outline(painter, face, radius, 3.0, theme::WHITE);
        }
        if focused {
            ui::outline(painter, face.expand(3.0), radius + 3.0, 2.0, theme::WHITE);
        }
        ui::symbol(painter, ui::SHAPES[tile.color as usize % ui::SHAPES.len()], if selected { theme::WHITE } else { ink }, face);
    }
}

fn cell_at(board: Rect, cell: f32, pos: kit::egui::Pos2) -> Option<Cell> {
    if !board.contains(pos) {
        return None;
    }
    let col = ((pos.x - board.left()) / cell) as i32;
    let row = ((board.bottom() - pos.y) / cell) as i32;
    Some(Cell { col: col.min(COLS as i32 - 1), row: row.min(ROWS as i32 - 1) })
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        let moving = self.animate(seconds);
        self.handle_keys(ui);

        // Sizes: the board gets whatever room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let board_height = (area.height() - 66.0 - 24.0 - 100.0).max(120.0);
        let width = (area.width() - 20.0).min(board_height * COLS as f32 / ROWS as f32).min(900.0);
        let cell = (width / COLS as f32).floor();
        let board_size = vec2(cell * COLS as f32, cell * ROWS as f32);
        let column = Rect::from_min_size(pos2(area.center().x - board_size.x / 2.0 - 10.0, area.top()), vec2(board_size.x + 20.0, area.height()));

        let stats = [
            ("Score", ui::thousands(self.state.present.score)),
            ("Best", ui::thousands(self.state.best.get(&self.state.colors).copied().unwrap_or(0))),
            ("Tiles", (self.rules.count_tiles)(self.board()).to_string()),
        ];
        let top = ui::header(ui, column, "SameGame", &stats);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), board_size);
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);

        // The mouse.
        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        match response.hover_pos() {
            Some(pos) if moved || !self.keyboard => {
                self.cursor = cell_at(board, cell, pos);
                self.keyboard = false;
            }
            None if !self.keyboard => self.cursor = None,
            _ => {}
        }
        if response.clicked()
            && let Some(cell) = response.interact_pointer_pos().and_then(|pos| cell_at(board, cell, pos))
        {
            self.remove(cell);
        }

        // The tiles.
        let group = self.selection();
        let selected: HashSet<u32> =
            if (self.rules.is_removable)(&group) { group.iter().map(|tile| tile.id).collect() } else { HashSet::new() };
        let focused = if self.keyboard { self.active_cell().and_then(|cell| (self.rules.tile_at)(self.board(), cell)) } else { None };
        let painter = ui.painter().with_clip_rect(board.expand(6.0));
        for (id, at) in &self.positions {
            if let Some(tile) = self.tiles.get(id) {
                self.draw_tile(&painter, board, cell, *tile, *at, 1.0, selected.contains(id), focused == Some(*tile));
            }
        }
        for (tile, at, age) in &self.popping {
            self.draw_tile(&painter, board, cell, *tile, *at, 1.0 - age / POP_SECONDS * 0.7, false, false);
        }

        // The line under the board, and the controls.
        let readout = self.describe(&group);
        ui.painter().text(pos2(board.left(), board.bottom() + 20.0), kit::egui::Align2::LEFT_TOP, readout, ui::regular(16.0), theme::MUTED);
        let row = Rect::from_min_size(pos2(board.left(), board.bottom() + 52.0), vec2(board.width(), 40.0));
        let mut action: Option<Action> = None;
        let has_past = !self.state.past.is_empty();
        let colors_now = self.state.colors;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.label(RichText::new("Colors").font(ui::regular(16.0)).color(theme::MUTED));
            ui.spacing_mut().item_spacing.x = 6.0;
            for colors in COLOR_COUNTS {
                let look = if colors == colors_now { Look::Selected } else { Look::Plain };
                if ui::button(ui, &colors.to_string(), look, true).clicked() {
                    action = Some(Box::new(move |app: &mut App| app.new_game(colors)));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if ui::button(ui, "New game", Look::Plain, true).clicked() {
                    action = Some(Box::new(move |app: &mut App| app.new_game(colors_now)));
                }
                if ui::button(ui, "Restart", Look::Plain, has_past).clicked() {
                    action = Some(Box::new(App::restart));
                }
                if ui::button(ui, "Undo", Look::Plain, has_past).clicked() {
                    action = Some(Box::new(App::undo));
                }
            });
        });

        // The end of the game.
        if self.is_over() && self.over_for > 0.5 {
            let present = &self.state.present;
            let tiles_left = (self.rules.count_tiles)(self.board());
            let (title, line) = if tiles_left == 0 {
                ("Board cleared!", "1,000 point bonus included.".to_owned())
            } else {
                ("No moves left", format!("{} left.", ui::count(tiles_left, "tile")))
            };
            let badge = present.is_record.then_some("New best");
            if ui::result_panel(ui, board, title, &[line], Some(ui::thousands(present.score)), badge, "New game") {
                action = Some(Box::new(move |app: &mut App| app.new_game(colors_now)));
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
