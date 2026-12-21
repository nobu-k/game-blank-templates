//! Snake on the screen: the board, the numbers, the buttons, and the snake
//! gliding from cell to cell. Every rule comes from self.rules, so this runs
//! on a learner's functions too.

use kit::egui::{
    self, Align, Align2, Event, Key, Layout, Modifiers, Pos2, Rect, Response, Sense, Ui, UiBuilder, Vec2, pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{COLS, Cell, Direction, Ending, GameState, ROWS, Status};
use crate::{Rules, pictures, state};

const BEST_KEY: &str = "snake.best";

/// More parts than this can't fit on the board, so they aren't drawn.
const MAX_PARTS: usize = (COLS * ROWS) as usize;

/// How far the mouse has to move on the board, button down, to steer.
const SWIPE_DISTANCE: f32 = 24.0;

/// Every other square of the board: the board with 3.5% white over it.
const LIGHT_SQUARE: egui::Color32 = egui::Color32::from_rgb(30, 44, 54);

/// How long new food takes to pop up.
const POP_SECONDS: f32 = 0.24;

/// The last two parts get smaller toward the tip of the tail.
fn part_size(index: usize, length: usize) -> f32 {
    let from_tail = length - 1 - index;
    if from_tail >= 2 { 1.0 } else { 0.84 + from_tail as f32 * 0.08 }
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

/// The web version's cubic-bezier(0.3, 0, 0.3, 1.5): grows a little too big,
/// then settles.
fn pop_scale(progress: f32) -> f32 {
    if progress >= 1.0 {
        return 1.0;
    }
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let t = (low + high) / 2.0;
        let x = 3.0 * (1.0 - t).powi(2) * t * 0.3 + 3.0 * (1.0 - t) * t * t * 0.3 + t.powi(3);
        if x < progress { low = t } else { high = t }
    }
    let t = (low + high) / 2.0;
    3.0 * (1.0 - t) * t * t * 1.5 + t.powi(3)
}

fn ending_text(ending: Option<Ending>) -> &'static str {
    match ending {
        Some(Ending::Wall) => "The snake hit the wall.",
        Some(Ending::Itself) => "The snake ran into itself.",
        Some(Ending::Full) => "The snake fills the whole board.",
        None => "",
    }
}

fn arrow(key: Key) -> Option<Direction> {
    match key {
        Key::ArrowUp => Some(Direction::Up),
        Key::ArrowDown => Some(Direction::Down),
        Key::ArrowLeft => Some(Direction::Left),
        Key::ArrowRight => Some(Direction::Right),
        _ => None,
    }
}

/// By the key's place on the keyboard, so W A S D work on any layout.
fn letter(place: Key) -> Option<Direction> {
    match place {
        Key::W => Some(Direction::Up),
        Key::S => Some(Direction::Down),
        Key::A => Some(Direction::Left),
        Key::D => Some(Direction::Right),
        _ => None,
    }
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    saved_best: u32,
    /// Where each part was before the last move, so it can glide on from there.
    glide_from: Vec<Cell>,
    glide: f32,
    food_age: f32,
    over_for: f32,
    /// Where the mouse went down on the board, or was when it last steered.
    swipe_from: Option<Pos2>,
    swiped: bool,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best = storage::get(BEST_KEY).filter(|best| *best > 0).unwrap_or(0) as u32;
        let state = state::start_game(&rules, best, random.next_f64(), 0);
        App {
            rules,
            random,
            glide_from: state.snake.clone(),
            saved_best: state.best,
            state,
            glide: 0.0,
            food_age: 0.0,
            over_for: 0.0,
            swipe_from: None,
            swiped: false,
            board_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Changes the game, for tests.
    pub fn set_state(&mut self, state: GameState) {
        self.glide_from = state.snake.clone();
        self.state = state;
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    pub fn new_game(&mut self) {
        self.state = state::new_game(&self.rules, &self.state, self.random.next_f64());
        self.glide_from = self.state.snake.clone();
        self.food_age = 0.0;
        self.over_for = 0.0;
    }

    fn steer(&mut self, direction: Direction) {
        self.state = state::steer(&self.rules, &self.state, direction);
    }

    fn toggle_pause(&mut self) {
        self.state = state::toggle_pause(&self.state);
    }

    /// A click on the board starts the game, or goes on after a pause.
    fn tap(&mut self) {
        if matches!(self.state.status, Status::Ready | Status::Paused) {
            self.toggle_pause();
        }
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let presses: Vec<(Key, Key)> = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key { key, physical_key, pressed: true, modifiers, .. }
                        if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
                    {
                        Some((*key, physical_key.unwrap_or(*key)))
                    }
                    _ => None,
                })
                .collect()
        });
        for (key, place) in presses {
            let over = self.state.status == Status::Over;
            if let Some(direction) = arrow(key).or_else(|| letter(place))
                && !over
            {
                self.steer(direction);
            } else if (place == Key::P || key == Key::Space) && !over {
                self.toggle_pause();
            } else if key == Key::Enter && over {
                self.new_game();
            } else {
                continue;
            }
            // So a button with the focus doesn't take the key too.
            ui.ctx().input_mut(|input| input.consume_key(Modifiers::NONE, key));
        }
    }

    /// Moves the game on, and the gliding and popping with it.
    fn update(&mut self, seconds: f32) {
        let before = self.state.clone();
        self.state = state::advance(&self.rules, &self.state, seconds as f64, self.random.next_f64());
        if self.state.snake != before.snake {
            self.glide_from = before.snake;
            self.glide = 0.0;
        } else {
            self.glide += seconds;
        }
        if self.state.food != before.food {
            self.food_age = 0.0;
        } else {
            self.food_age += seconds;
        }
        self.over_for = if self.state.status == Status::Over { self.over_for + seconds } else { 0.0 };
        if self.state.best != self.saved_best {
            storage::set(BEST_KEY, i64::from(self.state.best));
            self.saved_best = self.state.best;
        }
    }

    fn readout(&self) -> &'static str {
        match self.state.status {
            Status::Ready => "Press an arrow key or W A S D to start. Space or P pauses.",
            Status::Playing => "Eat the apples to grow. Keep clear of the walls and your tail.",
            Status::Paused => "Paused. Press Space or P to go on.",
            Status::Over => ending_text(self.state.ending),
        }
    }

    /// Whether something is still moving on the screen.
    fn moving(&self) -> bool {
        let interval = state::move_seconds(&self.rules, &self.state) as f32;
        self.state.status == Status::Playing
            || self.glide < interval
            || self.food_age < POP_SECONDS
            || (self.state.status == Status::Over && self.over_for < 0.6)
    }

    fn handle_mouse(&mut self, ui: &Ui, response: &Response) {
        if response.is_pointer_button_down_on() {
            if self.swipe_from.is_none() {
                self.swipe_from = ui.input(|input| input.pointer.press_origin());
                self.swiped = false;
            }
            if let (Some(from), Some(pos)) = (self.swipe_from, ui.input(|input| input.pointer.interact_pos()))
                && let Some(direction) = swipe_direction(pos - from)
            {
                self.steer(direction);
                // Measure the next swipe from here, so one long drag can turn twice.
                self.swipe_from = Some(pos);
                self.swiped = true;
            }
        } else {
            self.swipe_from = None;
        }
        if response.clicked() && !self.swiped {
            self.tap();
        }
    }

    fn draw_board(&self, ui: &Ui, board: Rect, cell: f32) {
        let painter = ui.painter().with_clip_rect(board);
        // A faint checkerboard, each square one cell.
        let light = LIGHT_SQUARE;
        for row in 0..ROWS {
            for col in 0..COLS {
                if (col + row) % 2 == 1 {
                    let min = board.min + vec2(col as f32, row as f32) * cell;
                    painter.rect_filled(Rect::from_min_size(min, vec2(cell, cell)), 0.0, light);
                }
            }
        }
        let center = |col: f32, row: f32| board.min + vec2(col + 0.5, row + 0.5) * cell;

        if let Some(food) = self.state.food {
            let scale = pop_scale(self.food_age / POP_SECONDS);
            pictures::apple(&painter, center(food.col as f32, food.row as f32), (cell - 2.0) * scale);
        }

        let parts = &self.state.snake[..self.state.snake.len().min(MAX_PARTS)];
        let interval = state::move_seconds(&self.rules, &self.state) as f32;
        let progress = if interval > 0.0 { (self.glide / interval).min(1.0) } else { 1.0 };
        let size = cell - 3.0;
        // From the tail to the head, so the head is on top.
        for (index, part) in parts.iter().enumerate().rev() {
            let (mut col, mut row) = (part.col as f32, part.row as f32);
            if let Some(from) = self.glide_from.get(index) {
                col = from.col as f32 + (col - from.col as f32) * progress;
                row = from.row as f32 + (row - from.row as f32) * progress;
            }
            if index == 0 {
                pictures::head(&painter, center(col, row), size, state::facing(&self.state), self.state.status == Status::Over);
            } else {
                pictures::body(&painter, center(col, row), size, index % 2 == 1, part_size(index, parts.len()));
            }
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        // Leaving the window pauses the game, so the snake doesn't crash unseen.
        if !ui.input(|input| input.focused) {
            self.state = state::pause(&self.state);
        }
        self.update(seconds);

        // Sizes: the board gets whatever room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let board_height = (area.height() - 66.0 - 24.0 - 104.0).max(150.0);
        let width = (area.width() - 20.0).min(board_height * COLS as f32 / ROWS as f32).min(960.0);
        let cell = (width / COLS as f32).floor();
        let board_size = vec2(cell * COLS as f32, cell * ROWS as f32);
        let column = Rect::from_min_size(pos2(area.center().x - board_size.x / 2.0 - 10.0, area.top()), vec2(board_size.x + 20.0, area.height()));
        let stats = [("Score", self.state.score.to_string()), ("Best", self.state.best.to_string())];
        let top = ui::header(ui, column, "Snake", &stats);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), board_size);
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);

        let response = ui.interact(board, ui.id().with("board"), Sense::click_and_drag());
        self.handle_mouse(ui, &response);
        self.draw_board(ui, board, cell);

        // The line under the board, and the buttons.
        ui.painter().text(pos2(board.left(), board.bottom() + 20.0), Align2::LEFT_TOP, self.readout(), ui::regular(16.0), theme::MUTED);
        let row = Rect::from_min_size(pos2(board.left(), board.bottom() + 52.0), vec2(board.width(), 40.0));
        let status = self.state.status;
        let mut new_game = false;
        let mut toggle = false;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            new_game |= ui::button(ui, "New game", Look::Plain, true).clicked();
            let label = match status {
                Status::Ready => "Start",
                Status::Paused => "Resume",
                _ => "Pause",
            };
            toggle |= ui::button_min_width(ui, label, Look::Plain, status != Status::Over, 104.0).clicked();
        });

        // Over the board: the end of the game, or the pause.
        if status == Status::Over && self.over_for > 0.5 {
            let title = if self.state.ending == Some(Ending::Full) { "You win!" } else { "Game over" };
            let badge = self.state.is_record.then_some("New best");
            let lines = [self.readout().to_owned()];
            new_game |= ui::result_panel(ui, board, title, &lines, Some(self.state.score.to_string()), badge, "New game");
        } else if status == Status::Paused {
            toggle |= ui::result_panel(ui, board, "Paused", &["Press Space or P to go on.".to_owned()], None, None, "Resume");
        }

        if new_game {
            self.new_game();
        } else if toggle {
            self.toggle_pause();
        }
        if self.moving() {
            ui.ctx().request_repaint();
        }
    }
}
