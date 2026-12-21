//! Bricks on the screen: the wall, the paddle and the ball, the numbers and the
//! buttons. Every rule comes from self.rules, so this runs on a learner's
//! functions too.

use kit::egui::{
    self, Align, Align2, Color32, Event, Key, Layout, Mesh, Modifiers, Painter, Rect, Response, RichText, Sense, Shape, Ui,
    UiBuilder, pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{storage, theme};

use crate::model::{BALL_RADIUS, Brick, GameState, HEIGHT, PADDLE_HEIGHT, PADDLE_WIDTH, PADDLE_Y, Serve, Status, WIDTH};
use crate::{Rules, state};

const BEST_KEY: &str = "bricks.best";

/// The web version's --white, for the paddle, the ball and the banner.
pub const CHALK: Color32 = Color32::from_rgb(242, 245, 247);

/// How long a broken brick takes to swell and fade, and a new level's banner to appear.
const BURST_SECONDS: f32 = 0.24;
const BANNER_SECONDS: f32 = 0.36;

/// What a key does in the game.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Role {
    Left,
    Right,
    Launch,
    Pause,
    Enter,
}

fn role(key: Key, place: Key) -> Option<Role> {
    match key {
        Key::ArrowLeft => Some(Role::Left),
        Key::ArrowRight => Some(Role::Right),
        Key::ArrowUp => Some(Role::Launch),
        Key::Space => Some(Role::Pause),
        Key::Enter => Some(Role::Enter),
        // By the key's place on the keyboard, so A and D work on any layout.
        _ => match place {
            Key::A => Some(Role::Left),
            Key::D => Some(Role::Right),
            Key::W => Some(Role::Launch),
            Key::P => Some(Role::Pause),
            _ => None,
        },
    }
}

/// CSS's ease-out, cubic-bezier(0, 0, 0.58, 1).
fn ease_out(progress: f32) -> f32 {
    if progress >= 1.0 {
        return 1.0;
    }
    if progress <= 0.0 {
        return 0.0;
    }
    let (mut low, mut high) = (0.0f32, 1.0f32);
    for _ in 0..20 {
        let t = (low + high) / 2.0;
        let x = 3.0 * (1.0 - t) * t * t * 0.58 + t.powi(3);
        if x < progress { low = t } else { high = t }
    }
    let t = (low + high) / 2.0;
    3.0 * (1.0 - t) * t * t + t.powi(3)
}

/// A number kept to a size that can be drawn, for a ball a learner's code sent far away.
fn finite(value: f64) -> f32 {
    if value.is_nan() { 1e5 } else { value.clamp(-1e5, 1e5) as f32 }
}

/// The color of the field at at, from 0 at the top to 1 at the bottom: light
/// falls from the top, and the floor under the paddle is darker.
fn field_color(at: f32) -> Color32 {
    if at < 0.45 {
        theme::mix(theme::BOARD, Color32::WHITE, 0.04 * (1.0 - at / 0.45))
    } else {
        theme::mix(theme::BOARD, Color32::BLACK, 0.18 * (at - 0.45) / 0.55)
    }
}

/// The field's background, with rounded corners.
fn draw_background(painter: &Painter, board: Rect) {
    let radius = 6.0f32;
    let height = board.height();
    let mut ys: Vec<f32> = (0..=6).map(|i| i as f32).collect();
    ys.push(height * 0.45);
    ys.extend((0..=6).map(|i| height - 6.0 + i as f32));
    let mut mesh = Mesh::default();
    for &y in &ys {
        let edge = y.min(height - y);
        let inset = if edge < radius { radius - (radius * radius - (radius - edge).powi(2)).sqrt() } else { 0.0 };
        let color = field_color(y / height);
        mesh.colored_vertex(pos2(board.left() + inset, board.top() + y), color);
        mesh.colored_vertex(pos2(board.right() - inset, board.top() + y), color);
    }
    for row in 0..ys.len() as u32 - 1 {
        let a = row * 2;
        mesh.add_triangle(a, a + 1, a + 2);
        mesh.add_triangle(a + 1, a + 3, a + 2);
    }
    painter.add(Shape::mesh(mesh));
}

/// A brick in spot, grown by grown around its middle and drawn at opacity:
/// its face, a shine along the top, and the mark of its row.
fn draw_brick(painter: &Painter, row: u32, spot: Rect, scale: f32, grown: f32, opacity: f32) {
    let spot = Rect::from_center_size(spot.center(), spot.size() * grown);
    let unit = scale * grown;
    let (fill, ink) = theme::PIECES[row as usize % theme::PIECES.len()];
    painter.rect_filled(spot, 3.5 * unit, fill.gamma_multiply(opacity));
    let shine = Rect::from_min_size(spot.min + vec2(3.0, 2.0) * unit, vec2((spot.width() - 6.0 * unit).max(0.0), 2.5 * unit));
    painter.rect_filled(shine, 1.25 * unit, theme::mix(fill, Color32::WHITE, 0.28).gamma_multiply(opacity));
    let size = (spot.height() * 0.72).min(spot.width() * 0.5);
    ui::symbol(painter, ui::SHAPES[row as usize % ui::SHAPES.len()], ink.gamma_multiply(opacity), Rect::from_center_size(spot.center(), vec2(size, size)));
}

/// A plain button that keeps its width when its label changes.
fn wide_button(ui: &mut Ui, label: &str, enabled: bool) -> Response {
    let button = egui::Button::new(RichText::new(label).font(ui::bold(16.0)).color(theme::TEXT)).min_size(vec2(104.0, 40.0));
    ui.add_enabled(enabled, button)
}

pub struct App {
    rules: Rules,
    state: GameState,
    saved_best: u32,
    /// Whether the left and the right keys are held down.
    left: bool,
    right: bool,
    /// Bricks broken lately, each with the seconds since it broke.
    bursts: Vec<(Brick, f32)>,
    seen_hits: u32,
    banner_age: f32,
    over_for: f32,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let best = storage::get(BEST_KEY).filter(|best| *best > 0).unwrap_or(0) as u32;
        let state = state::start_game(&rules, best);
        App {
            rules,
            saved_best: state.best,
            state,
            left: false,
            right: false,
            bursts: Vec::new(),
            seen_hits: 0,
            banner_age: 0.0,
            over_for: 0.0,
            board_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Changes the game, for tests.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    pub fn new_game(&mut self) {
        self.state = state::new_game(&self.rules, &self.state);
        self.over_for = 0.0;
        self.steer_with_keys();
    }

    fn toggle_pause(&mut self) {
        self.state = state::toggle_pause(&self.rules, &self.state);
    }

    fn launch(&mut self) {
        self.state = state::launch(&self.rules, &self.state);
    }

    fn aim(&mut self, x: f64) {
        self.state = state::aim(&self.rules, &self.state, x);
    }

    fn steer_with_keys(&mut self) {
        let steer = if self.left == self.right { 0 } else if self.right { 1 } else { -1 };
        if steer != self.state.steer {
            self.state = state::steer(&self.state, steer);
        }
    }

    /// A click on the board launches the ball, or goes on after a pause.
    fn tap(&mut self) {
        if matches!(self.state.status, Status::Serve | Status::Paused) {
            self.toggle_pause();
        }
    }

    /// Leaving the window pauses the game, so the ball isn't lost unseen.
    fn leave(&mut self) {
        self.left = false;
        self.right = false;
        if self.state.status == Status::Playing || self.state.steer != 0 {
            self.state = state::pause(&self.state);
        }
    }

    fn showing_banner(&self) -> bool {
        self.state.status == Status::Serve && self.state.serve == Serve::Cleared
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let keys: Vec<(Key, Key, bool, bool, Modifiers)> = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key { key, physical_key, pressed, repeat, modifiers, .. } => {
                        Some((*key, physical_key.unwrap_or(*key), *pressed, *repeat, *modifiers))
                    }
                    _ => None,
                })
                .collect()
        });
        for (key, place, pressed, repeat, modifiers) in keys {
            let Some(role) = role(key, place) else { continue };
            if !pressed {
                match role {
                    Role::Left => self.left = false,
                    Role::Right => self.right = false,
                    _ => continue,
                }
                self.steer_with_keys();
                continue;
            }
            if modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd {
                continue;
            }
            let status = self.state.status;
            match role {
                Role::Left => {
                    self.left = true;
                    self.steer_with_keys();
                }
                Role::Right => {
                    self.right = true;
                    self.steer_with_keys();
                }
                Role::Launch if status == Status::Serve => self.launch(),
                Role::Pause if status != Status::Over => {
                    if !repeat {
                        self.toggle_pause();
                    }
                }
                Role::Enter if status == Status::Over => self.new_game(),
                _ => continue,
            }
            // So a button with the focus doesn't take the key too.
            ui.ctx().input_mut(|input| input.consume_key(Modifiers::NONE, key));
        }
    }

    /// The paddle follows the mouse over the board, and a click launches.
    fn handle_mouse(&mut self, ui: &Ui, response: &Response, board: Rect) {
        let moved_to = ui.input(|input| {
            input.events.iter().rev().find_map(|event| match event {
                Event::PointerMoved(pos) if board.contains(*pos) => Some(*pos),
                _ => None,
            })
        });
        if let Some(pos) = moved_to {
            self.aim(f64::from((pos.x - board.left()) / board.width()) * WIDTH);
        }
        if response.clicked() {
            self.tap();
        }
    }

    /// Moves the game on, and the bursts and the banner with it.
    fn update(&mut self, seconds: f32) {
        self.state = state::advance(&self.rules, &self.state, f64::from(seconds));
        // Each broken brick swells and fades once.
        for burst in &mut self.bursts {
            burst.1 += seconds;
        }
        self.bursts.retain(|(_, age)| *age < BURST_SECONDS);
        let hits = self.state.hits;
        if hits < self.seen_hits {
            self.bursts.clear();
        } else if hits > self.seen_hits {
            let broken = &self.state.broken;
            let fresh = ((hits - self.seen_hits) as usize).min(broken.len());
            self.bursts.extend(broken[broken.len() - fresh..].iter().map(|brick| (*brick, 0.0)));
        }
        self.seen_hits = hits;
        self.banner_age = if self.showing_banner() { self.banner_age + seconds } else { 0.0 };
        self.over_for = if self.state.status == Status::Over { self.over_for + seconds } else { 0.0 };
        if self.state.best != self.saved_best {
            storage::set(BEST_KEY, i64::from(self.state.best));
            self.saved_best = self.state.best;
        }
    }

    fn readout(&self) -> String {
        let state = &self.state;
        let launch = "Click or press Space to launch.";
        match state.status {
            Status::Serve => match state.serve {
                Serve::Missed => {
                    let lives = if state.lives == 1 { "1 life".to_owned() } else { format!("{} lives", state.lives) };
                    format!("Missed! {lives} left. {launch}")
                }
                Serve::Cleared => format!("Level {}: the ball is a little faster. {launch}", state.level),
                Serve::Start => format!("Move the paddle with the mouse, the arrow keys or A D. {launch}"),
            },
            Status::Playing => "Break every brick. Don’t let the ball past the paddle.".to_owned(),
            Status::Paused => "Paused. Press Space or P to go on.".to_owned(),
            Status::Over => format!("The last ball got away on level {}.", state.level),
        }
    }

    /// Whether something is still moving on the screen.
    fn moving(&self) -> bool {
        let status = self.state.status;
        status == Status::Playing
            || (status == Status::Serve && self.state.steer != 0)
            || !self.bursts.is_empty()
            || (self.showing_banner() && self.banner_age < BANNER_SECONDS)
            || (status == Status::Over && self.over_for < 0.6)
    }

    fn draw_field(&self, painter: &Painter, board: Rect, scale: f32) {
        draw_background(painter, board);
        let at = |x: f64, y: f64| board.min + vec2(finite(x), finite(y)) * scale;
        let spot = |brick: &Brick| {
            let spot = Rect::from_min_max(at(brick.x, brick.y), at(brick.x + brick.width, brick.y + brick.height));
            (spot.width() <= board.width() * 2.0 && spot.height() <= board.height() * 2.0).then_some(spot)
        };
        for brick in &self.state.bricks {
            if let Some(place) = spot(brick) {
                draw_brick(painter, brick.row, place, scale, 1.0, 1.0);
            }
        }
        // Broken bricks swell and fade where they were.
        for (brick, age) in &self.bursts {
            if let Some(place) = spot(brick) {
                let done = ease_out(age / BURST_SECONDS);
                draw_brick(painter, brick.row, place, scale, 1.0 + 0.35 * done, 1.0 - done);
            }
        }

        let ball = self.state.ball;
        if self.state.status == Status::Serve {
            // A short dotted line shows where a waiting ball will go.
            let dx = state::launch_side(self.state.paddle) * state::LAUNCH_ANGLE.sin();
            let dy = -state::LAUNCH_ANGLE.cos();
            for step in 0..5 {
                let reach = BALL_RADIUS + 8.0 + step as f64 * 7.0;
                painter.circle_filled(at(ball.x + dx * reach, ball.y + dy * reach), 1.25 * scale, CHALK.gamma_multiply(0.7));
            }
        }

        let paddle = state::paddle_rect(self.state.paddle);
        let paddle_spot = Rect::from_min_size(at(paddle.x, PADDLE_Y), vec2(PADDLE_WIDTH as f32, PADDLE_HEIGHT as f32) * scale);
        painter.rect_filled(paddle_spot, paddle_spot.height() / 2.0, CHALK);
        let shine = Rect::from_min_size(paddle_spot.min + vec2(6.0, 2.0) * scale, vec2(paddle_spot.width() - 12.0 * scale, 2.0 * scale));
        painter.rect_filled(shine, scale, Color32::WHITE);

        if self.state.status != Status::Over {
            let center = at(ball.x, ball.y);
            let radius = BALL_RADIUS as f32 * scale;
            // A soft glow, brighter toward the ball.
            for ring in 0..6 {
                painter.circle_filled(center, radius + 3.0 * scale * (1.0 - ring as f32 / 6.0), Color32::from_white_alpha(14));
            }
            painter.circle_filled(center, radius, CHALK);
        }
    }

    /// The number of a new level, over the field until the ball is launched.
    fn draw_banner(&self, painter: &Painter, board: Rect) {
        let done = ease_out(self.banner_age / BANNER_SECONDS);
        let full = (board.width() * 0.045).clamp(24.0, 40.0);
        let size = full * (0.8 + 0.2 * done);
        let top = board.top() - 10.0 + 0.42 * (board.height() + 20.0);
        let center = pos2(board.center().x, top + full * 0.65);
        let words = format!("Level {}", self.state.level);
        painter.text(center + vec2(0.0, 2.0), Align2::CENTER_CENTER, &words, ui::bold(size), Color32::from_black_alpha((110.0 * done) as u8));
        painter.text(center, Align2::CENTER_CENTER, &words, ui::bold(size), CHALK.gamma_multiply(done));
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        if !ui.input(|input| input.focused) {
            self.leave();
        }
        self.update(seconds);

        // Sizes: the board gets whatever room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let board_height = (area.height() - 66.0 - 24.0 - 104.0).max(150.0);
        let width = (area.width() - 20.0).min(board_height * (WIDTH / HEIGHT) as f32).min(940.0);
        let scale = width / WIDTH as f32;
        let board_size = vec2(WIDTH as f32, HEIGHT as f32) * scale;
        let column = Rect::from_min_size(pos2(area.center().x - board_size.x / 2.0 - 10.0, area.top()), vec2(board_size.x + 20.0, area.height()));
        let state = &self.state;
        let stats = [
            ("Score", state.score.to_string()),
            ("Level", state.level.to_string()),
            ("Lives", state.lives.to_string()),
            ("Best", state.best.to_string()),
        ];
        let top = ui::header(ui, column, "Bricks", &stats);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), board_size);
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);

        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        self.handle_mouse(ui, &response, board);
        self.draw_field(&ui.painter().with_clip_rect(board), board, scale);
        if self.showing_banner() {
            self.draw_banner(ui.painter(), board);
        }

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
                Status::Serve => "Launch",
                Status::Paused => "Resume",
                _ => "Pause",
            };
            toggle |= wide_button(ui, label, status != Status::Over).clicked();
        });

        // Over the board: the end of the game, or the pause.
        if status == Status::Over && self.over_for > 0.5 {
            let badge = self.state.is_record.then_some("New best");
            let lines = [self.readout()];
            new_game |= ui::result_panel(ui, board, "Game over", &lines, Some(self.state.score.to_string()), badge, "New game");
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
