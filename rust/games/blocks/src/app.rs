//! Falling Blocks on the screen: the well, the numbers, the next piece, the
//! buttons, and the keyboard. Every rule comes from self.rules, so this runs
//! on a learner's functions too.

use kit::egui::{
    Align, Align2, Color32, Event, Key, Layout, Modifiers, Rect, Sense, Ui, UiBuilder, pos2, vec2,
};
use kit::ui::{self, Look as ButtonLook};
use kit::{Random, storage, theme};

use crate::model::{CLEAR_SECONDS, COLS, Cell, GameState, ROWS, Status};
use crate::pictures::{self, Action, Arrow, Look};
use crate::{Rules, state};

const BEST_KEY: &str = "blocks.best";

/// How long a button of the pad has to be held before it repeats, and how often then.
const FIRST_REPEAT_SECONDS: f32 = 0.22;
const REPEAT_SECONDS: f32 = 0.07;

/// The pad's buttons, left to right.
const PAD: [Action; 5] = [
    Action::Left,
    Action::Rotate,
    Action::Right,
    Action::Down,
    Action::Drop,
];

/// Sizes: the frame around the well, the columns beside it, and the cells of
/// the well and of the next piece.
const FRAME: f32 = 10.0;
const LEFT_WIDTH: f32 = 144.0;
const LEFT_GAP: f32 = 32.0;
const SIDE_WIDTH: f32 = 128.0;
const SIDE_GAP: f32 = 14.0;
const PAD_WIDTH: f32 = 56.0;
const PAD_HEIGHT: f32 = 48.0;
const PAD_GAP: f32 = 6.0;
const NEXT_CELL: f32 = 18.0;
const MIN_CELL: f32 = 12.0;
const MAX_CELL: f32 = 30.0;
/// From the bottom of the frame: the line about the game, then the pad.
const BELOW_WELL: f32 = 24.0 + 24.0 + 14.0 + PAD_HEIGHT;

/// How long the blocks take to fade when the game ends, and when the panel comes.
const FADE_SECONDS: f32 = 0.4;
const RESULT_DELAY: f32 = 0.5;

/// What the keys do, as listed beside the well. Arrows are drawn, not written.
enum KeyName {
    Arrow(Arrow),
    Text(&'static str),
}

const KEYS: [(&[KeyName], &str); 5] = [
    (
        &[KeyName::Arrow(Arrow::Left), KeyName::Arrow(Arrow::Right)],
        "Move",
    ),
    (&[KeyName::Arrow(Arrow::Up), KeyName::Text("X")], "Rotate"),
    (&[KeyName::Arrow(Arrow::Down)], "Faster"),
    (&[KeyName::Text("Space")], "Drop"),
    (&[KeyName::Text("P")], "Pause"),
];

/// Held down, only these repeat: not turns or drops.
fn repeats(action: Action) -> bool {
    matches!(action, Action::Left | Action::Right | Action::Down)
}

fn plural(count: u32, noun: &str) -> String {
    ui::count(count as usize, noun)
}

fn is_in_well(cell: &Cell) -> bool {
    (0..COLS).contains(&cell.col) && (0..ROWS).contains(&cell.row)
}

/// CSS timing functions such as ease-in, for the clearing animation.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, progress: f32) -> f32 {
    if progress <= 0.0 {
        return 0.0;
    }
    if progress >= 1.0 {
        return 1.0;
    }
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..24 {
        let t = (low + high) / 2.0;
        let x = 3.0 * (1.0 - t).powi(2) * t * x1 + 3.0 * (1.0 - t) * t * t * x2 + t.powi(3);
        if x < progress { low = t } else { high = t }
    }
    let t = (low + high) / 2.0;
    3.0 * (1.0 - t).powi(2) * t * y1 + 3.0 * (1.0 - t) * t * t * y2 + t.powi(3)
}

/// How wide the numbers are side by side, as `ui::header` sets them.
fn stats_width(ui: &Ui, stats: &[(&str, String)]) -> f32 {
    let widths = stats.iter().map(|(label, value)| {
        56f32
            .max(ui::text_width(ui, value, ui::bold(24.0)))
            .max(ui::text_width(ui, label, ui::regular(14.0)))
    });
    widths.sum::<f32>() + 24.0 * stats.len().saturating_sub(1) as f32
}

/// Whether the title and the numbers fit side by side in width.
fn is_one_line(ui: &Ui, width: f32, stats: &[(&str, String)]) -> bool {
    ui::text_width(ui, "Falling Blocks", ui::bold(30.0)) + 24.0 + stats_width(ui, stats) <= width
}

/// The title and the numbers above the well, for windows too narrow to have
/// them beside it. The numbers go under the title if they don't fit beside it,
/// like the web version's. Returns the bottom.
fn draw_top(ui: &Ui, rect: Rect, stats: &[(&str, String)]) -> f32 {
    if is_one_line(ui, rect.width(), stats) {
        return ui::header(ui, rect, "Falling Blocks", stats);
    }
    let painter = ui.painter();
    painter.text(
        rect.left_top() + vec2(0.0, 8.0),
        Align2::LEFT_TOP,
        "Falling Blocks",
        ui::bold(30.0),
        theme::TEXT,
    );
    let mut x = rect.left();
    let y = rect.top() + 56.0;
    for (label, value) in stats {
        painter.text(
            pos2(x, y),
            Align2::LEFT_TOP,
            *label,
            ui::regular(14.0),
            theme::MUTED,
        );
        let right = painter
            .text(
                pos2(x, y + 18.0),
                Align2::LEFT_TOP,
                value,
                ui::bold(24.0),
                theme::TEXT,
            )
            .right();
        x = right.max(x + 56.0) + 18.0;
    }
    rect.top() + 112.0
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    saved_best: u32,
    over_for: f32,
    /// The pad button held down, and the seconds until it repeats.
    pad_pressed: Option<Action>,
    pad_timer: f32,
    frame_rect: Rect,
    pad_rects: Vec<(Action, Rect)>,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best = storage::get(BEST_KEY).filter(|best| *best > 0).unwrap_or(0) as u32;
        let state = state::start_game(&rules, best, [random.next_f64(), random.next_f64()]);
        App {
            rules,
            random,
            saved_best: state.best,
            state,
            over_for: 0.0,
            pad_pressed: None,
            pad_timer: 0.0,
            frame_rect: Rect::NOTHING,
            pad_rects: Vec::new(),
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Changes the game, for tests.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// Where the well and its frame were drawn last time.
    pub fn frame_rect(&self) -> Rect {
        self.frame_rect
    }

    /// Where a button of the pad was drawn last time.
    pub fn pad_rect(&self, action: Action) -> Rect {
        self.pad_rects
            .iter()
            .find(|(each, _)| *each == action)
            .map_or(Rect::NOTHING, |(_, rect)| *rect)
    }

    pub fn new_game(&mut self) {
        let random = [self.random.next_f64(), self.random.next_f64()];
        self.state = state::new_game(&self.rules, &self.state, random);
        self.over_for = 0.0;
    }

    fn toggle_pause(&mut self) {
        self.state = state::toggle_pause(&self.state);
    }

    fn act(&mut self, action: Action) {
        let rules = &self.rules;
        self.state = match action {
            Action::Left => state::move_sideways(rules, &self.state, -1),
            Action::Right => state::move_sideways(rules, &self.state, 1),
            Action::Rotate => state::turn(rules, &self.state),
            Action::Down => state::soft_drop(rules, &self.state, self.random.next_f64()),
            Action::Drop => state::hard_drop(rules, &self.state, self.random.next_f64()),
        };
    }

    /// A click on the well starts the game, or goes on after a pause.
    fn tap(&mut self) {
        if matches!(self.state.status, Status::Ready | Status::Paused) {
            self.toggle_pause();
        }
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let presses: Vec<(Key, Key, bool)> = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key {
                        key,
                        physical_key,
                        pressed: true,
                        repeat,
                        modifiers,
                    } if !(modifiers.ctrl
                        || modifiers.alt
                        || modifiers.command
                        || modifiers.mac_cmd) =>
                    {
                        Some((*key, physical_key.unwrap_or(*key), *repeat))
                    }
                    _ => None,
                })
                .collect()
        });
        for (key, place, repeat) in presses {
            let status = self.state.status;
            // By the key's place on the keyboard, like the other games here.
            let action = match key {
                Key::ArrowLeft => Some(Action::Left),
                Key::ArrowRight => Some(Action::Right),
                Key::ArrowDown => Some(Action::Down),
                Key::ArrowUp => Some(Action::Rotate),
                Key::Space => Some(Action::Drop),
                _ => (place == Key::X).then_some(Action::Rotate),
            };
            if let Some(action) = action {
                // The piece keys do nothing while paused or after the end.
                if matches!(status, Status::Ready | Status::Playing) && (!repeat || repeats(action))
                {
                    self.act(action);
                }
            } else if place == Key::P && status != Status::Over {
                if !repeat {
                    self.toggle_pause();
                }
            } else if key == Key::Escape && status == Status::Playing {
                self.state = state::pause(&self.state);
            } else if key == Key::Enter && status == Status::Over {
                self.new_game();
            } else {
                continue;
            }
            // So a button with the focus doesn't take the key too.
            ui.ctx()
                .input_mut(|input| input.consume_key(Modifiers::NONE, key));
        }
    }

    /// Moves the game on.
    fn update(&mut self, seconds: f32) {
        self.state = state::advance(
            &self.rules,
            &self.state,
            seconds as f64,
            self.random.next_f64(),
        );
        self.over_for = if self.state.status == Status::Over {
            self.over_for + seconds
        } else {
            0.0
        };
        if self.state.best != self.saved_best {
            storage::set(BEST_KEY, i64::from(self.state.best));
            self.saved_best = self.state.best;
        }
    }

    fn readout(&self) -> String {
        match self.state.status {
            Status::Ready => "Press an arrow key or Space to start.".to_owned(),
            Status::Playing => match self.state.last_clear {
                None => "Fill a whole row to clear it.".to_owned(),
                Some(clear) => {
                    let cleared = format!(
                        "Cleared {}: {} points.",
                        plural(clear.lines, "row"),
                        ui::thousands(clear.points)
                    );
                    match clear.level {
                        Some(level) => format!("{cleared} Level {level}!"),
                        None => cleared,
                    }
                }
            },
            Status::Paused => "Paused. Press P to go on.".to_owned(),
            Status::Over => "The blocks reached the top.".to_owned(),
        }
    }

    /// The title, and the numbers under it.
    fn draw_numbers(&self, ui: &Ui, left: f32, top: f32, stats: &[(&str, String)]) {
        let painter = ui.painter();
        for (index, word) in ["Falling", "Blocks"].into_iter().enumerate() {
            painter.text(
                pos2(left, top + index as f32 * 34.0),
                Align2::LEFT_TOP,
                word,
                ui::bold(30.0),
                theme::TEXT,
            );
        }
        let mut y = top + 2.0 * 34.0 + 26.0;
        for (label, value) in stats {
            painter.text(
                pos2(left, y),
                Align2::LEFT_TOP,
                *label,
                ui::regular(14.0),
                theme::MUTED,
            );
            painter.text(
                pos2(left, y + 18.0),
                Align2::LEFT_TOP,
                value,
                ui::bold(24.0),
                theme::TEXT,
            );
            y += 58.0;
        }
    }

    fn draw_well(&self, ui: &Ui, well_rect: Rect, cell: f32) {
        let painter = ui.painter().with_clip_rect(well_rect);
        let state = &self.state;
        painter.rect_filled(well_rect, 4.0, pictures::WELL);
        // Faint lines between the columns, to aim by.
        for col in 0..COLS {
            let x = well_rect.left() + col as f32 * cell;
            painter.rect_filled(
                Rect::from_min_size(pos2(x, well_rect.top()), vec2(1.0, well_rect.height())),
                0.0,
                pictures::WELL_LINE,
            );
        }
        ui::outline(&painter, well_rect, 4.0, 1.0, pictures::WELL_LINE);

        let place = |col: i32, row: i32| {
            Rect::from_min_size(
                well_rect.min + vec2(col as f32, row as f32) * cell,
                vec2(cell, cell),
            )
        };
        let dullness = if state.status == Status::Over {
            (self.over_for / FADE_SECONDS).min(1.0)
        } else {
            0.0
        };
        let plain = Look {
            dullness,
            ..Look::PLAIN
        };
        let progress = if state.clearing.is_empty() {
            0.0
        } else {
            (state.wait / CLEAR_SECONDS).min(1.0) as f32
        };

        for (row_index, row) in state.well.iter().take(ROWS as usize).enumerate() {
            let is_clearing = state.clearing.contains(&row_index);
            for (col, square) in row.iter().take(COLS as usize).enumerate() {
                let Some(shape) = square else { continue };
                let rect = place(col as i32, row_index as i32).shrink(1.0);
                if is_clearing {
                    // Brighter halfway, then squashed flat and gone.
                    let brightness = 1.0
                        + 0.6
                            * if progress < 0.5 {
                                progress / 0.5
                            } else {
                                (1.0 - progress) / 0.5
                            };
                    let shrink = cubic_bezier(0.42, 0.0, 1.0, 1.0, progress);
                    let squashed = Rect::from_center_size(
                        rect.center(),
                        vec2(rect.width(), rect.height() * (1.0 - shrink)),
                    );
                    if squashed.height() >= 0.5 {
                        pictures::block(
                            &painter,
                            squashed,
                            cell,
                            *shape,
                            Look {
                                dullness: 0.0,
                                brightness,
                                opacity: 1.0 - shrink,
                            },
                        );
                    }
                } else {
                    pictures::block(&painter, rect, cell, *shape, plain);
                }
            }
        }

        // Full rows light up, then shrink away.
        let eased = cubic_bezier(0.0, 0.0, 0.58, 1.0, progress);
        for &row in &state.clearing {
            if row < ROWS as usize {
                let center = pos2(
                    well_rect.center().x,
                    well_rect.top() + (row as f32 + 0.5) * cell,
                );
                let size = vec2(
                    well_rect.width() * (1.0 + 0.1 * eased),
                    cell * (1.0 - 0.8 * eased),
                );
                painter.rect_filled(
                    Rect::from_center_size(center, size),
                    0.0,
                    Color32::WHITE.gamma_multiply(0.85 * (1.0 - eased)),
                );
            }
        }

        let Some(piece) = state.piece else { return };
        let piece_cells: Vec<Cell> = (self.rules.cells_of)(piece)
            .into_iter()
            .filter(is_in_well)
            .collect();
        // An outline where the piece would land, wherever the piece doesn't hide it.
        let landed = state::landing(&self.rules, &state.well, piece);
        for ghost in (self.rules.cells_of)(landed)
            .into_iter()
            .filter(|cell| is_in_well(cell) && !piece_cells.contains(cell))
        {
            pictures::ghost(
                &painter,
                place(ghost.col, ghost.row).shrink(2.0),
                piece.shape,
            );
        }
        for cell_ in &piece_cells {
            pictures::block(
                &painter,
                place(cell_.col, cell_.row).shrink(1.0),
                cell,
                piece.shape,
                plain,
            );
        }
    }

    /// The shape that comes next, as it will look when it comes in.
    fn draw_next(&self, ui: &Ui, area: Rect) {
        let shape = self.state.next;
        let cells: Vec<Cell> = (self.rules.cells_of)(state::spawn(shape))
            .into_iter()
            .take(16)
            .collect();
        let (Some(left), Some(top)) = (
            cells.iter().map(|cell| cell.col).min(),
            cells.iter().map(|cell| cell.row).min(),
        ) else {
            return;
        };
        let width = cells.iter().map(|cell| cell.col).max().unwrap_or(left) - left + 1;
        let height = cells.iter().map(|cell| cell.row).max().unwrap_or(top) - top + 1;
        if width > 4 || height > 4 {
            return;
        }
        let origin = area.center() - vec2(width as f32, height as f32) * NEXT_CELL / 2.0;
        for cell in &cells {
            let min = origin + vec2((cell.col - left) as f32, (cell.row - top) as f32) * NEXT_CELL;
            let rect = Rect::from_min_size(min, vec2(NEXT_CELL, NEXT_CELL)).shrink(1.0);
            pictures::block(ui.painter(), rect, NEXT_CELL, shape, Look::PLAIN);
        }
    }

    /// The next piece, the keys, and the Pause and New game buttons. Returns
    /// whether Pause and New game were clicked.
    fn draw_side(&self, ui: &mut Ui, side: Rect) -> (bool, bool) {
        let painter = ui.painter().clone();
        let label = painter.text(
            pos2(side.left(), side.top() + 2.0),
            Align2::LEFT_TOP,
            "Next",
            ui::regular(13.0),
            theme::MUTED,
        );
        let next_box = Rect::from_min_size(
            pos2(side.left(), label.bottom() + 6.0),
            vec2(side.width(), 72.0),
        );
        painter.rect_filled(next_box, 12.0, theme::BOARD);
        self.draw_next(ui, next_box);

        let mut y = next_box.bottom() + 18.0;
        for (names, meaning) in KEYS {
            let mut x = side.left();
            for name in names {
                match name {
                    KeyName::Arrow(direction) => {
                        pictures::arrow(
                            &painter,
                            *direction,
                            Rect::from_min_size(pos2(x, y + 4.0), vec2(12.0, 12.0)),
                            theme::TEXT,
                        );
                        x += 17.0;
                    }
                    KeyName::Text(text) => {
                        x = painter
                            .text(
                                pos2(x, y),
                                Align2::LEFT_TOP,
                                *text,
                                ui::bold(14.0),
                                theme::TEXT,
                            )
                            .right()
                            + 5.0;
                    }
                }
            }
            painter.text(
                pos2(side.left() + 60.0, y),
                Align2::LEFT_TOP,
                meaning,
                ui::regular(14.0),
                theme::MUTED,
            );
            y += 25.0;
        }

        let status = self.state.status;
        let (mut toggle, mut new_game) = (false, false);
        let buttons = Rect::from_min_size(pos2(side.left(), y + 16.0), vec2(side.width(), 88.0));
        ui.scope_builder(
            UiBuilder::new()
                .max_rect(buttons)
                .layout(Layout::top_down_justified(Align::Center)),
            |ui| {
                ui.spacing_mut().item_spacing.y = 8.0;
                let label = match status {
                    Status::Ready => "Start",
                    Status::Paused => "Resume",
                    _ => "Pause",
                };
                toggle = ui::button(ui, label, ButtonLook::Plain, status != Status::Over).clicked();
                new_game = ui::button(ui, "New game", ButtonLook::Plain, true).clicked();
            },
        );
        (toggle, new_game)
    }

    /// Buttons for the mouse. Holding Left, Right or Down repeats, like holding a key.
    fn pad(&mut self, ui: &Ui, middle: f32, top: f32, seconds: f32) {
        let total = PAD.len() as f32 * PAD_WIDTH + (PAD.len() - 1) as f32 * PAD_GAP;
        let mut held = None;
        let mut clicked = None;
        self.pad_rects.clear();
        for (index, action) in PAD.into_iter().enumerate() {
            let rect = Rect::from_min_size(
                pos2(
                    middle - total / 2.0 + index as f32 * (PAD_WIDTH + PAD_GAP),
                    top,
                ),
                vec2(PAD_WIDTH, PAD_HEIGHT),
            );
            self.pad_rects.push((action, rect));
            let response = ui.interact(rect, ui.id().with(("pad", index)), Sense::click());
            let pressed = response.is_pointer_button_down_on() && response.contains_pointer();
            if pressed {
                held = Some(action);
            } else if response.clicked() && self.pad_pressed != Some(action) {
                // Pressed and let go between two frames.
                clicked = Some(action);
            }
            let (fill, edge, ink) = if pressed {
                (theme::ACCENT, theme::ACCENT, theme::ON_ACCENT)
            } else if response.hovered() {
                (theme::CONTROL, theme::ACCENT, theme::TEXT)
            } else {
                (theme::CONTROL, theme::CONTROL_EDGE, theme::TEXT)
            };
            let painter = ui.painter();
            painter.rect_filled(rect, 10.0, fill);
            ui::outline(painter, rect, 10.0, 1.0, edge);
            pictures::pad_icon(
                painter,
                action,
                Rect::from_center_size(rect.center(), vec2(24.0, 24.0)),
                ink,
            );
        }
        match (held, self.pad_pressed) {
            (Some(action), Some(before)) if action == before => {
                if repeats(action) {
                    self.pad_timer -= seconds;
                    while self.pad_timer <= 0.0 {
                        self.act(action);
                        self.pad_timer += REPEAT_SECONDS;
                    }
                }
            }
            (Some(action), _) => {
                self.pad_pressed = Some(action);
                self.pad_timer = FIRST_REPEAT_SECONDS;
                self.act(action);
            }
            (None, _) => self.pad_pressed = None,
        }
        if let Some(action) = clicked {
            self.act(action);
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        // Leaving the window pauses the game, so pieces don't pile up unseen.
        if !ui.input(|input| input.focused) {
            self.state = state::pause(&self.state);
            self.pad_pressed = None;
        }
        self.update(seconds);

        let state = self.state.clone();
        let stats = [
            ("Score", ui::thousands(state.score)),
            ("Lines", state.lines.to_string()),
            ("Level", state::level_for(state.lines).to_string()),
            ("Best", ui::thousands(state.best)),
        ];

        // The cells as big as fit. Wide windows have the title and the numbers
        // to the left of the well, others above it.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let mut cell = ((area.height() - 2.0 * FRAME - BELOW_WELL) / ROWS as f32)
            .floor()
            .clamp(MIN_CELL, MAX_CELL);
        let wide = area.width()
            >= LEFT_WIDTH + LEFT_GAP + 2.0 * FRAME + COLS as f32 * cell + SIDE_GAP + SIDE_WIDTH;
        let mut top_height = 0.0;
        if !wide {
            let by_width =
                ((area.width() - 2.0 * FRAME - SIDE_GAP - SIDE_WIDTH) / COLS as f32).floor();
            let width = 2.0 * FRAME + by_width.min(cell) * COLS as f32 + SIDE_GAP + SIDE_WIDTH;
            top_height = if is_one_line(ui, width, &stats) {
                66.0
            } else {
                112.0
            };
            let by_height = ((area.height() - top_height - 24.0 - 2.0 * FRAME - BELOW_WELL)
                / ROWS as f32)
                .floor();
            cell = cell.min(by_height).min(by_width).max(MIN_CELL);
        }
        let play_width = 2.0 * FRAME + COLS as f32 * cell + SIDE_GAP + SIDE_WIDTH;
        let height = 2.0 * FRAME + ROWS as f32 * cell + BELOW_WELL;
        let (left, top) = if wide {
            let left = (area.center().x - (LEFT_WIDTH + LEFT_GAP + play_width) / 2.0).round();
            let top = (area.top() + ((area.height() - height) / 2.0).max(0.0)).round();
            self.draw_numbers(ui, left, top, &stats);
            (left + LEFT_WIDTH + LEFT_GAP, top)
        } else {
            let left = (area.center().x - play_width / 2.0).round();
            let top = Rect::from_min_size(pos2(left, area.top()), vec2(play_width, top_height));
            (left, draw_top(ui, top, &stats) + 24.0)
        };

        let frame = Rect::from_min_size(
            pos2(left, top),
            vec2(
                COLS as f32 * cell + 2.0 * FRAME,
                ROWS as f32 * cell + 2.0 * FRAME,
            ),
        );
        self.frame_rect = frame;
        let well_rect = frame.shrink(FRAME);
        let response = ui.interact(frame, ui.id().with("well"), Sense::click());
        if response.clicked() {
            self.tap();
        }
        ui.painter().rect_filled(frame, 14.0, theme::BOARD);
        self.draw_well(ui, well_rect, cell);

        let side = Rect::from_min_size(
            pos2(frame.right() + SIDE_GAP, top),
            vec2(SIDE_WIDTH, frame.height()),
        );
        let (mut toggle, mut new_game) = self.draw_side(ui, side);

        // The line about the game, and the pad, under the well and the side.
        let middle = (frame.left() + side.right()) / 2.0;
        ui.painter().text(
            pos2(middle, frame.bottom() + 24.0),
            Align2::CENTER_TOP,
            self.readout(),
            ui::regular(16.0),
            theme::MUTED,
        );
        self.pad(ui, middle, frame.bottom() + 24.0 + 24.0 + 14.0, seconds);

        // Over the well: the end of the game, or the pause.
        let status = self.state.status;
        if status == Status::Over && self.over_for >= RESULT_DELAY {
            let badge = self.state.is_record.then_some("New best");
            let lines = [self.readout()];
            new_game |= ui::result_panel(
                ui,
                frame,
                "Game over",
                &lines,
                Some(ui::thousands(self.state.score)),
                badge,
                "New game",
            );
        } else if status == Status::Paused {
            toggle |= ui::result_panel(
                ui,
                frame,
                "Paused",
                &["Press P to go on.".to_owned()],
                None,
                None,
                "Resume",
            );
        }

        if new_game {
            self.new_game();
        } else if toggle {
            self.toggle_pause();
        }
        let moving = status == Status::Playing
            || (status == Status::Over && self.over_for < RESULT_DELAY + 0.1)
            || self.pad_pressed.is_some();
        if moving {
            ui.ctx().request_repaint();
        }
    }
}
