//! Maze on the screen: the maze, the numbers, the buttons, the keyboard and
//! the mouse. Every rule comes from self.rules, so this runs on a learner's
//! functions too.

use kit::egui::{Align, Align2, CursorIcon, Event, Key, Layout, Modifiers, Painter, Pos2, Rect, Ui, UiBuilder, Vec2, pos2, vec2};
use kit::ui::{self, Look, Stat};
use kit::{Random, storage, theme};

use crate::drawing::side;
use crate::mazes::{is_on_maze, watched};
use crate::model::{BestTimes, BumpKind, Cell, Direction, GameState, Maze, SIZES, Size, Status};
use crate::{Rules, pictures, state};

const SIZE_KEY: &str = "maze.size";

/// Best times are kept in tenths of a second, one key for each size.
fn best_key(size: Size) -> String {
    format!("maze.best.{}", size.id())
}

/// Room around the squares for the outer walls, in squares.
const PAD: f32 = 0.12;
/// The frame around the squares, and the widest the frame gets.
const FRAME: f32 = 10.0;
const MOST: f32 = 608.0;
/// The marker glides to its next square in this long, and shakes for this long at a wall.
const GLIDE_SECONDS: f32 = 0.08;
const NUDGE_SECONDS: f32 = 0.18;
const RESULT_DELAY: f32 = 0.5;

/// From the middle of a square to the middle of its side in direction.
fn toward(direction: Direction) -> Vec2 {
    match direction {
        Direction::Up => vec2(0.0, -0.5),
        Direction::Right => vec2(0.5, 0.0),
        Direction::Down => vec2(0.0, 0.5),
        Direction::Left => vec2(-0.5, 0.0),
    }
}

/// Seconds as minutes, seconds and tenths, such as 1:05.3.
pub fn format_time(seconds: f64) -> String {
    let tenths = (seconds * 10.0 + 1e-6).floor().max(0.0) as i64;
    format!("{}:{:02}.{}", tenths / 600, tenths % 600 / 10, tenths % 10)
}

fn load_best() -> BestTimes {
    SIZES.map(|size| storage::get(&best_key(size)).filter(|&tenths| tenths > 0).map(|tenths| tenths as f64 / 10.0))
}

fn load_size() -> Size {
    storage::get(SIZE_KEY).and_then(|index| usize::try_from(index).ok()).and_then(|index| SIZES.get(index).copied()).unwrap_or(Size::Small)
}

/// What is going on, in words, under the maze.
fn describe(state: &GameState, is_off_maze: bool, is_dead_end: bool, way: &[Cell]) -> String {
    match state.status {
        Status::Carving => return "Carving a new maze… Press any arrow key or click it to skip.".into(),
        Status::Won => return format!("You made it in {}!", format_time(state.seconds)),
        _ => {}
    }
    if is_off_maze {
        return "You’re outside the maze!".into();
    }
    match state.bump.map(|bump| bump.kind) {
        Some(BumpKind::Wall) => return "A wall is in the way.".into(),
        Some(BumpKind::Edge) => return "That’s the edge of the maze.".into(),
        Some(BumpKind::Far) => return "Click a square right next to you.".into(),
        None => {}
    }
    if state.show_way {
        return if way.is_empty() { "No way to the exit found.".into() } else { format!("The exit is {} away.", ui::count(way.len() - 1, "step")) };
    }
    if is_dead_end {
        return "A dead end. Turn back!".into();
    }
    if state.status == Status::Ready { "Walk to the flag with the arrow keys or W A S D." } else { "Hold an arrow key to keep walking." }.into()
}

/// A press on the maze: where it started (or the last step was measured from),
/// and whether it has walked or skipped the carving since.
struct Drag {
    start: Pos2,
    walked: bool,
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    saved_best: BestTimes,
    over_for: f32,
    /// Where the marker is drawn, in squares, gliding from where it was to the player.
    glide_from: Vec2,
    glide_to: Cell,
    glide_age: f32,
    shown_round: u32,
    /// The direction of the last bump the marker shook for, and how long ago.
    nudge: (Option<Direction>, f32),
    nudged: u32,
    /// The way to the exit, worked out again only when you move.
    way_for: Option<(u32, Cell)>,
    way: Vec<Cell>,
    drag: Option<Drag>,
    squares_rect: Rect,
    /// The size of a square on the screen.
    unit: f32,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let state = state::start_round(&rules, load_size(), load_best(), true, 0, &mut || random.next_f64());
        App {
            rules,
            random,
            saved_best: state.best,
            over_for: 0.0,
            glide_from: vec2(state.player.col as f32, state.player.row as f32),
            glide_to: state.player,
            glide_age: GLIDE_SECONDS,
            shown_round: state.round,
            nudge: (None, NUDGE_SECONDS),
            nudged: 0,
            way_for: None,
            way: Vec::new(),
            drag: None,
            squares_rect: Rect::NOTHING,
            unit: 1.0,
            state,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Puts the game in this state, for tests.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    pub fn new_round(&mut self, size: Size) {
        let random = &mut self.random;
        self.state = state::new_round(&self.rules, &self.state, size, true, &mut || random.next_f64());
        storage::set(SIZE_KEY, size.index() as i64);
    }

    pub fn toggle_way(&mut self) {
        self.state = state::toggle_way(&self.state);
    }

    pub fn showing_result(&self) -> bool {
        self.state.status == Status::Won && self.over_for >= RESULT_DELAY
    }

    /// A point of the maze on the screen, from its column and row in squares.
    fn place(&self, col: f32, row: f32) -> Pos2 {
        self.squares_rect.min + vec2(PAD + col, PAD + row) * self.unit
    }

    /// The middle of a square on the screen, where it was drawn last time.
    pub fn cell_center(&self, cell: Cell) -> Pos2 {
        self.place(cell.col as f32 + 0.5, cell.row as f32 + 0.5)
    }

    fn cell_at(&self, pos: Pos2) -> Cell {
        let at = (pos - self.squares_rect.min) / self.unit - Vec2::splat(PAD);
        Cell { col: at.x.floor() as i32, row: at.y.floor() as i32 }
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let keys: Vec<(Key, Key, bool, bool, Modifiers)> = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key { key, physical_key, pressed, repeat, modifiers } => Some((*key, physical_key.unwrap_or(*key), *pressed, *repeat, *modifiers)),
                    _ => None,
                })
                .collect()
        });
        for (key, place, pressed, repeat, modifiers) in keys {
            // The arrow keys, and W A S D by their place on the keyboard, so they work on any layout.
            let direction = match key {
                Key::ArrowUp => Some(Direction::Up),
                Key::ArrowRight => Some(Direction::Right),
                Key::ArrowDown => Some(Direction::Down),
                Key::ArrowLeft => Some(Direction::Left),
                _ => match place {
                    Key::W => Some(Direction::Up),
                    Key::D => Some(Direction::Right),
                    Key::S => Some(Direction::Down),
                    Key::A => Some(Direction::Left),
                    _ => None,
                },
            };
            if !pressed {
                if let Some(direction) = direction {
                    self.state = state::release(&self.state, direction);
                }
                continue;
            }
            if modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd {
                continue;
            }
            let status = self.state.status;
            if let Some(direction) = direction {
                // Holding a key walks on by itself, at its own pace.
                if !repeat {
                    self.state = state::press(&self.rules, &self.state, direction);
                }
            } else if status == Status::Carving && matches!(key, Key::Space | Key::Enter | Key::Escape) {
                self.state = state::skip(&self.state);
            } else if status == Status::Won && key == Key::Enter {
                if !repeat {
                    self.new_round(self.state.size);
                }
            } else {
                continue;
            }
            // So a button with the focus doesn't take the key too.
            ui.ctx().input_mut(|input| input.consume_key(Modifiers::NONE, key));
        }
    }

    /// A click on a square next to you steps there; a drag takes a step for
    /// about every square the mouse moves. A press during the carving skips it.
    fn handle_pointer(&mut self, ui: &Ui) {
        let (pressed, released, down, origin, pos) = ui.input(|input| {
            let pointer = &input.pointer;
            (pointer.primary_pressed(), pointer.primary_released(), pointer.primary_down(), pointer.press_origin(), pointer.interact_pos())
        });
        if pressed && let Some(origin) = origin.filter(|origin| self.squares_rect.contains(*origin)) {
            let carving = self.state.status == Status::Carving;
            self.drag = Some(Drag { start: origin, walked: carving });
            if carving {
                self.state = state::skip(&self.state);
            }
        }
        if down && !pressed && let Some(pos) = pos {
            self.handle_drag(pos);
        }
        if released {
            if let Some(drag) = self.drag.take()
                && !drag.walked
                && let Some(pos) = pos
            {
                self.state = state::walk_to(&self.rules, &self.state, self.cell_at(pos));
            }
        } else if !down {
            self.drag = None;
        }
    }

    fn handle_drag(&mut self, pos: Pos2) {
        let Some(drag) = &self.drag else { return };
        let reach = (self.unit * 0.75).clamp(14.0, 44.0);
        let delta = pos - drag.start;
        let is_sideways = delta.x.abs() >= delta.y.abs();
        let distance = if is_sideways { delta.x } else { delta.y };
        let steps = ((distance.abs() / reach).floor() as usize).min(3);
        if steps == 0 {
            return;
        }
        let direction = match (is_sideways, distance > 0.0) {
            (true, true) => Direction::Right,
            (true, false) => Direction::Left,
            (false, true) => Direction::Down,
            (false, false) => Direction::Up,
        };
        for _ in 0..steps {
            self.state = state::drag_step(&self.rules, &self.state, direction);
        }
        // Measure on from here, so a long drag keeps walking.
        let walked = steps as f32 * reach * distance.signum();
        let start = if is_sideways { pos2(drag.start.x + walked, pos.y) } else { pos2(pos.x, drag.start.y + walked) };
        self.drag = Some(Drag { start, walked: true });
    }

    /// The game seconds later, and the marker's animations with it.
    fn update(&mut self, seconds: f32) {
        self.state = state::advance(&self.rules, &self.state, f64::from(seconds));
        let state = &self.state;
        self.over_for = if state.status == Status::Won { self.over_for + seconds } else { 0.0 };
        if state.best != self.saved_best {
            for size in SIZES {
                if let Some(best) = state.best[size.index()] {
                    storage::set(&best_key(size), (best * 10.0).round() as i64);
                }
            }
            self.saved_best = state.best;
        }
        // The marker glides to a new square, and jumps to the start of a new round.
        let player = self.state.player;
        if self.state.round != self.shown_round {
            self.shown_round = self.state.round;
            (self.glide_from, self.glide_to, self.glide_age) = (vec2(player.col as f32, player.row as f32), player, GLIDE_SECONDS);
        } else if player != self.glide_to {
            (self.glide_from, self.glide_to, self.glide_age) = (self.marker_place(), player, 0.0);
        } else {
            self.glide_age += seconds;
        }
        match self.state.bump {
            Some(bump) if bump.count != self.nudged => {
                self.nudged = bump.count;
                self.nudge = (bump.direction, 0.0);
            }
            bump => {
                self.nudge.1 += seconds;
                if bump.is_none() {
                    self.nudged = 0;
                }
            }
        }
    }

    /// Where the marker is now, in squares, on its way to the player.
    fn marker_place(&self) -> Vec2 {
        let t = (self.glide_age / GLIDE_SECONDS).min(1.0);
        let to = vec2(self.glide_to.col as f32, self.glide_to.row as f32);
        self.glide_from + (to - self.glide_from) * t
    }

    /// How far the marker is pushed toward a wall it bumped into, in squares.
    fn nudge_offset(&self) -> Vec2 {
        let (Some(direction), age) = self.nudge else { return Vec2::ZERO };
        if age >= NUDGE_SECONDS {
            return Vec2::ZERO;
        }
        let progress = age / NUDGE_SECONDS;
        let amount = if progress < 0.4 { theme::ease_out(progress / 0.4) } else { 1.0 - theme::ease_out((progress - 0.4) / 0.6) };
        toward(direction) * 2.0 * 0.12 * amount
    }

    /// The way to the exit while Show way is on.
    fn current_way(&mut self) -> Vec<Cell> {
        let state = &self.state;
        if !state.show_way || !state::is_walking(state) || !is_on_maze(&state.maze, state.player) {
            self.way_for = None;
            self.way.clear();
            return Vec::new();
        }
        let key = (state.round, state.player);
        if self.way_for != Some(key) {
            let squares = state.size.squares();
            let exit = Cell { col: squares as i32 - 1, row: squares as i32 - 1 };
            let rules = self.rules;
            // A search that goes back and forth forever stops with a message.
            self.way = watched(squares, || (rules.shortest_way)(&state.maze, state.player, exit));
            self.way_for = Some(key);
        }
        self.way.clone()
    }

    /// The square under the mouse, if a click there takes you one step.
    fn hovered(&self, hover: Option<Pos2>) -> Option<Cell> {
        let pos = hover.filter(|pos| self.squares_rect.contains(*pos))?;
        let state = &self.state;
        if !state::is_walking(state) {
            return None;
        }
        let cell = self.cell_at(pos);
        let direction = (self.rules.direction_to)(state.player, cell)?;
        if is_on_maze(&state.maze, state.player) && !(self.rules.can_step)(&state.maze, state.player, direction) {
            return None;
        }
        Some(cell)
    }

    /// A square on the screen, smaller by inset (in squares) on every side.
    fn square(&self, col: usize, row: usize, inset: f32) -> Rect {
        Rect::from_min_max(self.place(col as f32 + inset, row as f32 + inset), self.place(col as f32 + 1.0 - inset, row as f32 + 1.0 - inset))
    }

    fn draw_maze(&self, painter: &Painter, squares: usize, way: &[Cell], openings: &[Direction], hovered: Option<Cell>) {
        let state = &self.state;
        let unit = self.unit;
        let center = |cell: Cell| self.place(cell.col as f32 + 0.5, cell.row as f32 + 0.5);
        // Squares next to each other overlap by half a pixel, so no seam shows between them.
        let fill = |grid: &Vec<Vec<bool>>, shown: bool, color| {
            for (row, line) in grid.iter().enumerate() {
                for (col, &each) in line.iter().enumerate() {
                    if each == shown {
                        painter.rect_filled(self.square(col, row, 0.0).expand(0.5), 0.0, color);
                    }
                }
            }
        };
        if let Some(carving) = &state.carving {
            fill(&carving.carved, false, pictures::ROCK);
            for pair in carving.stack.windows(2) {
                pictures::bar(painter, center(pair[0]), center(pair[1]), 0.22 * unit, pictures::dig());
            }
        } else {
            fill(&state.trail, true, pictures::trail());
        }

        let last = squares as f32 - 1.0;
        pictures::exit_flag(painter, self.place(last, last), unit);

        // Dots every half square, from just past you to just before the exit.
        for (index, pair) in way.windows(2).enumerate() {
            let (a, b) = (center(pair[0]), center(pair[1]));
            if index > 0 {
                pictures::way_dot(painter, a, unit);
            }
            pictures::way_dot(painter, a + (b - a) / 2.0, unit);
        }

        self.draw_walls(painter, state.carving.as_ref().map_or(&state.maze, |carving| &carving.maze), squares);

        if let Some(cell) = hovered.filter(|_| state.carving.is_none()) {
            let (Ok(col), Ok(row)) = (usize::try_from(cell.col), usize::try_from(cell.row)) else { return };
            let veil = self.square(col, row, 0.1);
            painter.rect_filled(veil, 0.0, kit::egui::Color32::from_white_alpha(20));
            painter.rect_stroke(veil, 0.0, kit::egui::Stroke::new(0.04 * unit, kit::egui::Color32::from_white_alpha(115)), kit::egui::StrokeKind::Inside);
        }

        let player = vec2(state.player.col as f32, state.player.row as f32);
        for &direction in openings {
            // Just past the side, in the square it leads to.
            let at = player + Vec2::splat(0.5) + toward(direction) * 1.36;
            pictures::opening(painter, self.place(at.x, at.y), direction, unit);
        }

        match &state.carving {
            Some(carving) => {
                if let Some(&digger) = carving.stack.last() {
                    pictures::digger(painter, center(digger), unit);
                }
            }
            None => {
                let at = self.marker_place() + Vec2::splat(0.5) + self.nudge_offset();
                pictures::marker(painter, self.place(at.x, at.y), unit);
            }
        }
    }

    /// Every wall as a line with round ends. Walls in a row are drawn as one line.
    fn draw_walls(&self, painter: &Painter, maze: &Maze, squares: usize) {
        let width = pictures::wall_width(squares) * self.unit;
        let rows = maze.len() as i64;
        let cols = maze.iter().map(Vec::len).max().unwrap_or(0) as i64;
        let shows = |a: Option<bool>, b: Option<bool>| a == Some(true) || b == Some(true);
        let at = |col: i64, row: i64| self.place(col as f32, row as f32);
        // Across, one line of walls above each row and below the last.
        for row in 0..=rows {
            let mut run = None;
            for col in 0..=cols {
                let wall = col < cols && shows(side(maze, row - 1, col, Direction::Down), side(maze, row, col, Direction::Up));
                match (wall, run) {
                    (true, None) => run = Some(col),
                    (false, Some(start)) => {
                        pictures::bar(painter, at(start, row), at(col, row), width, pictures::WALL);
                        run = None;
                    }
                    _ => {}
                }
            }
        }
        // Down, one line of walls left of each column and right of the last.
        for col in 0..=cols {
            let mut run = None;
            for row in 0..=rows {
                let wall = row < rows && shows(side(maze, row, col - 1, Direction::Right), side(maze, row, col, Direction::Left));
                match (wall, run) {
                    (true, None) => run = Some(row),
                    (false, Some(start)) => {
                        pictures::bar(painter, at(col, start), at(col, row), width, pictures::WALL);
                        run = None;
                    }
                    _ => {}
                }
            }
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        // Leaving the window lets go of the keys, so you don't walk on unseen.
        if !ui.input(|input| input.focused) && !self.state.held.is_empty() {
            self.state = state::release_all(&self.state);
        }
        self.update(seconds);

        let size = self.state.size;
        let squares = size.squares();
        let best = self.state.best[size.index()].map_or("–".to_owned(), format_time);
        let stats = [
            Stat::new("Time", format_time(self.state.seconds)).min_width(72.0),
            Stat::new("Steps", self.state.steps.to_string()),
            Stat::new("Best", best),
        ];

        // The frame as big as fits, with the controls in one row under it, or two.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let names: Vec<&str> = SIZES.iter().map(|size| size.name()).collect();
        let size_width = ui::text_width(ui, "Size", ui::regular(16.0))
            + 10.0
            + names.iter().map(|name| (ui::text_width(ui, name, ui::bold(16.0)) + 24.0).max(40.0) + 6.0).sum::<f32>();
        let actions_width = ["Show way", "New maze"].iter().map(|label| ui::text_width(ui, label, ui::bold(16.0)) + 32.0).sum::<f32>() + 8.0;
        let mut side = MOST.min(area.width()).min(area.height() - 66.0 - 10.0 - 82.0);
        let two_rows = size_width + 16.0 + actions_width > side;
        if two_rows {
            side = side.min(area.height() - 66.0 - 10.0 - 130.0);
        }
        let side = side.max(160.0).floor();
        let left = (area.center().x - side / 2.0).round();
        ui::header_stats(ui, Rect::from_min_size(pos2(left, area.top()), vec2(side, 66.0)), "Maze", &stats);
        let frame = Rect::from_min_size(pos2(left, area.top() + 66.0 + 10.0), vec2(side, side));
        self.squares_rect = frame.shrink(FRAME);
        self.unit = self.squares_rect.width() / (squares as f32 + 2.0 * PAD);
        ui::board_frame(ui.painter(), self.squares_rect);

        self.handle_pointer(ui);
        let hovered = self.hovered(ui.input(|input| input.pointer.hover_pos()));
        if hovered.is_some() {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        let way = self.current_way();
        let openings = state::openings(&self.rules, &self.state);
        self.draw_maze(&ui.painter().with_clip_rect(self.squares_rect), squares, &way, &openings, hovered);

        // The line under the maze, and the controls.
        let is_off_maze = !is_on_maze(&self.state.maze, self.state.player);
        let readout = describe(&self.state, is_off_maze, state::is_dead_end(&self.rules, &self.state), &way);
        ui.painter().text(pos2(left, frame.bottom() + 10.0), Align2::LEFT_TOP, readout, ui::regular(16.0), theme::MUTED);
        let walking = state::is_walking(&self.state);
        let way_look = if self.state.show_way { Look::Selected } else { Look::Plain };
        let (mut chosen, mut toggle, mut fresh) = (None, false, false);
        let mut actions = |ui: &mut Ui, right_to_left: bool| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if right_to_left {
                fresh |= ui::button(ui, "New maze", Look::Plain, true).clicked();
                toggle |= ui::button(ui, "Show way", way_look, walking).clicked();
            } else {
                toggle |= ui::button(ui, "Show way", way_look, walking).clicked();
                fresh |= ui::button(ui, "New maze", Look::Plain, true).clicked();
            }
        };
        let row = Rect::from_min_size(pos2(left, frame.bottom() + 42.0), vec2(side, 40.0));
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            chosen = ui::choice_row(ui, "Size", &names, Some(size.index()), true).map(|index| SIZES[index]);
            if !two_rows {
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| actions(ui, true));
            }
        });
        if two_rows {
            let below = row.translate(vec2(0.0, 48.0));
            ui.scope_builder(UiBuilder::new().max_rect(below).layout(Layout::left_to_right(Align::Center)), |ui| actions(ui, false));
        }

        // The end of the round.
        if self.showing_result() {
            let lines = [ui::count(self.state.steps as usize, "step")];
            let notes: Vec<String> =
                if self.state.helped { vec!["You used Show way, so this time".into(), "doesn’t count for Best.".into()] } else { Vec::new() };
            let panel = ui::Panel {
                title: "You made it!",
                lines: &lines,
                score: Some(format_time(self.state.seconds)),
                badge: self.state.is_record.then_some("New best"),
                notes: &notes,
                buttons: &["New maze"],
                ..ui::Panel::default()
            };
            fresh |= ui::result_panel_with(ui, frame, &panel).clicked.is_some();
        }

        if let Some(size) = chosen {
            self.new_round(size);
        } else if fresh {
            self.new_round(self.state.size);
        } else if toggle {
            self.toggle_way();
        }

        let status = self.state.status;
        let moving = matches!(status, Status::Carving | Status::Playing)
            || !self.state.held.is_empty()
            || self.glide_age < GLIDE_SECONDS
            || self.nudge.1 < NUDGE_SECONDS
            || (status == Status::Won && self.over_for < RESULT_DELAY + 0.1);
        if moving {
            ui.ctx().request_repaint();
        }
    }
}
