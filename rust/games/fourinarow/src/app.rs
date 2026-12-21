//! Four in a Row on the screen: the board, the tally, the choices and the computer.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::HashSet;

use kit::egui::{
    Align, Align2, Color32, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Stroke, StrokeKind,
    Ui, UiBuilder, Vec2, pos2, vec2,
};
use kit::{Random, theme, ui};

use crate::describe::line_name;
use crate::model::{Board, COLS, Cell, Disc, GameState, LEVELS, Level, ROWS};
use crate::{Rules, saved, state};

/// How long the computer seems to think, in seconds.
const COMPUTER_DELAY: f32 = 0.5;
/// How long the line shows before the result covers the middle.
const RESULT_DELAY: f32 = 1.0;
const SPACE: Color32 = theme::BOARD_LINE;
const SPACE_HOVER: Color32 = Color32::from_rgb(47, 71, 91);
const NUMBER: Color32 = Color32::from_rgb(169, 188, 203);
/// Between spaces, and the board's widest width, as in the web version.
const GAP: f32 = 7.0;
const MAX_WIDTH: f32 = 650.0;
const MIDDLE: usize = COLS / 2;
const DIGITS: [Key; COLS] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7];

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Medium => "Medium",
        Level::Hard => "Hard",
    }
}

fn disc_name(disc: Disc) -> &'static str {
    match disc {
        Disc::Red => "Red",
        Disc::Yellow => "Yellow",
    }
}

/// A disc's color, and the darker ink for the mark on it.
fn colors(disc: Disc) -> (Color32, Color32) {
    match disc {
        Disc::Red => (theme::RED, theme::RED_INK),
        Disc::Yellow => (theme::YELLOW, theme::YELLOW_INK),
    }
}

fn ease_in_circle(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    1.0 - (1.0 - t * t).sqrt()
}

fn ease_out_circle(t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    (1.0 - (t - 1.0) * (t - 1.0)).sqrt()
}

/// How far above its space a new disc is, age seconds after it was dropped:
/// it falls faster and faster from drop points up, and bounces.
fn fall_height(age: f32, row: usize, drop: f32, size: f32) -> f32 {
    let t = age / (0.18 + row as f32 * 0.045);
    let bounce = 0.08 * size;
    if t >= 1.0 {
        0.0
    } else if t < 0.72 {
        drop * (1.0 - ease_in_circle(t / 0.72))
    } else if t < 0.86 {
        bounce * ease_out_circle((t - 0.72) / 0.14)
    } else {
        bounce * (1.0 - ease_in_circle((t - 0.86) / 0.14))
    }
}

/// value moved toward target by at most step.
fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target { (value + step).min(target) } else { (value - step).max(target) }
}

/// Draws a disc in a square of size points around center, laid out as the
/// web version's 24 x 24 picture: red ones are round, yellow ones square, so
/// they differ in shape, not only in color. Its colors are mixed with
/// background as far as opacity says, and a lit disc has a white edge.
pub fn draw_disc(painter: &Painter, disc: Disc, center: Pos2, size: f32, opacity: f32, background: Color32, lit: bool) {
    let unit = size / 24.0;
    let (body, ink) = colors(disc);
    let (body, ink, edge) = (theme::mix(background, body, opacity), theme::mix(background, ink, opacity), theme::mix(background, theme::WHITE, opacity));
    match disc {
        Disc::Red => {
            painter.circle_filled(center, 10.0 * unit, body);
            if lit {
                painter.circle_stroke(center, 10.0 * unit, Stroke::new(1.5 * unit, edge));
            }
            painter.circle_stroke(center, 5.0 * unit, Stroke::new(1.75 * unit, ink));
        }
        Disc::Yellow => {
            let square = Rect::from_center_size(center, vec2(18.5, 18.5) * unit);
            painter.rect_filled(square, 4.5 * unit, body);
            if lit {
                painter.rect_stroke(square, 4.5 * unit, Stroke::new(1.5 * unit, edge), StrokeKind::Middle);
            }
            let mark = Rect::from_center_size(center, vec2(9.0, 9.0) * unit);
            painter.rect_stroke(mark, 1.5 * unit, Stroke::new(1.75 * unit, ink), StrokeKind::Middle);
        }
    }
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The column picked with the keyboard, or None while the mouse is used.
    cursor: Option<usize>,
    hovered: Option<usize>,
    /// The board the computer is thinking about, the column it picked, and for how long.
    plan_for: Option<Board>,
    plan: Option<usize>,
    thinking: f32,
    /// The board on which the computer found no column to play, if any.
    stuck_on: Option<Board>,
    // Animations: how long ago each disc was dropped or lit up, and the fades.
    seen: Board,
    disc_ages: [[Option<f32>; COLS]; ROWS],
    lit_ages: [[Option<f32>; COLS]; ROWS],
    hover_fade: [f32; COLS],
    ghost_fade: [f32; COLS],
    numbers_fade: f32,
    won_for: f32,
    over_for: f32,
    board_rect: Rect,
}

enum Action {
    Players(u8),
    Level(Level),
    NewGame,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let (players, level) = saved::load_options();
        App {
            rules,
            random: Random::new(),
            state: state::start_game(players, level, saved::load_tally()),
            cursor: None,
            hovered: None,
            plan_for: None,
            plan: None,
            thinking: 0.0,
            stuck_on: None,
            seen: [[None; COLS]; ROWS],
            disc_ages: [[None; COLS]; ROWS],
            lit_ages: [[None; COLS]; ROWS],
            hover_fade: [0.0; COLS],
            ghost_fade: [0.0; COLS],
            numbers_fade: 0.0,
            won_for: 0.0,
            over_for: 0.0,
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

    /// A column, gaps included: a click anywhere in it drops a disc there.
    pub fn column_rect(&self, col: usize) -> Rect {
        let width = self.board_rect.width() / COLS as f32;
        Rect::from_min_size(self.board_rect.min + vec2(col as f32 * width, 0.0), vec2(width, self.board_rect.height()))
    }

    /// Where a space was drawn last time.
    pub fn space_rect(&self, col: usize, row: usize) -> Rect {
        let width = self.board_rect.width() / COLS as f32;
        let height = (self.board_rect.height() - (ROWS - 1) as f32 * GAP) / ROWS as f32;
        let min = self.board_rect.min + vec2(col as f32 * width + GAP / 2.0, row as f32 * (height + GAP));
        Rect::from_min_size(min, vec2(width - GAP, height))
    }

    fn column_at(&self, pos: Pos2) -> Option<usize> {
        if !self.board_rect.contains(pos) {
            return None;
        }
        let col = ((pos.x - self.board_rect.left()) / self.board_rect.width() * COLS as f32) as usize;
        Some(col.min(COLS - 1))
    }

    // Actions

    fn act(&mut self, action: Action) {
        self.state = match action {
            Action::Players(players) => state::choose_players(&self.state, players),
            Action::Level(level) => state::choose_level(&self.state, level),
            Action::NewGame => state::new_game(&self.state),
        };
        saved::save_options(self.state.players, self.state.level);
    }

    pub fn drop(&mut self, col: usize) {
        let before = self.state;
        self.state = state::drop(&self.rules, &self.state, col);
        if self.state.tally != before.tally {
            saved::save_tally(&self.state.tally);
        }
    }

    fn try_drop(&mut self, col: usize) {
        if self.next_disc().is_some() {
            self.drop(col);
        }
    }

    // What the board says

    fn winning_cells(&self) -> Option<Vec<Cell>> {
        (self.rules.winner)(&self.state.board).map(|won| won.cells)
    }

    fn winner(&self) -> Option<Disc> {
        (self.rules.winner)(&self.state.board).map(|won| won.disc)
    }

    fn is_over(&self) -> bool {
        state::is_over(&self.rules, &self.state.board)
    }

    fn is_computers_turn(&self) -> bool {
        self.state.players == 1 && !self.is_over() && (self.rules.next_disc)(&self.state.board) == Disc::Yellow
    }

    /// The disc a click drops now, or None while clicks do nothing.
    fn next_disc(&self) -> Option<Disc> {
        if self.is_over() || self.is_computers_turn() { None } else { Some((self.rules.next_disc)(&self.state.board)) }
    }

    /// The row where a disc dropped into each column lands, or None.
    fn landings(&self) -> [Option<usize>; COLS] {
        let board = &self.state.board;
        std::array::from_fn(|col| (self.rules.lowest_empty_row)(board, col).filter(|&row| row < ROWS && board[row][col].is_none()))
    }

    /// The four that won, or before that any four in a row: in learning
    /// mode, they light up a step before they win.
    fn lit(&self) -> HashSet<Cell> {
        match self.winning_cells() {
            Some(cells) => cells.into_iter().filter(|&cell| state::on_board(cell)).collect(),
            None => state::lit_cells(&self.rules, &self.state.board),
        }
    }

    fn result_shows(&self) -> bool {
        self.is_over() && self.over_for > RESULT_DELAY
    }

    /// "You" and "The computer" with 1 player, "Red" and "Yellow" with 2.
    fn name_of(&self, disc: Disc) -> &'static str {
        match (self.state.players, disc) {
            (2, _) => disc_name(disc),
            (_, Disc::Red) => "You",
            (_, Disc::Yellow) => "The computer",
        }
    }

    fn title(&self) -> String {
        match (self.winner(), self.state.players) {
            (None, _) => "It’s a draw".into(),
            (Some(won), 2) => format!("{} wins!", disc_name(won)),
            (Some(Disc::Red), _) => "You win!".into(),
            (Some(Disc::Yellow), _) => "The computer wins".into(),
        }
    }

    fn how(&self) -> String {
        match self.winning_cells() {
            Some(cells) => format!("Four {}.", line_name(&cells)),
            None => "Nobody got four in a row.".into(),
        }
    }

    fn describe_turn(&self) -> String {
        let board = &self.state.board;
        if self.is_over() {
            let title = self.title();
            return format!("{title}{} {}", if title.ends_with('!') { "" } else { "." }, self.how());
        }
        if self.is_computers_turn() {
            if self.stuck_on != Some(*board) {
                return "The computer is thinking…".into();
            }
            if (self.rules.valid_columns)(board).is_empty() {
                return "The computer can’t find a free column.".into();
            }
            return "The computer can’t decide where to play.".into();
        }
        let Some(last) = self.state.last_move else {
            return if self.state.players == 1 {
                "You play red, the round discs. Pick a column.".into()
            } else {
                "Red begins, with round discs. Yellow plays the square ones.".into()
            };
        };
        let said = format!("{} dropped a disc into column {}.", self.name_of(last.disc), last.col + 1);
        if self.state.players == 1 { said } else { format!("{said} {}’s turn.", disc_name((self.rules.next_disc)(board))) }
    }

    pub fn readout(&self) -> String {
        let mut focused = String::new();
        if let (Some(cursor), Some(_)) = (self.cursor, self.next_disc()) {
            let full = self.landings()[cursor].is_none();
            focused = format!("Column {}{}. ", cursor + 1, if full { " is full" } else { "" });
        }
        focused + &self.describe_turn()
    }

    // Input

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, step) in [(Key::ArrowLeft, -1), (Key::ArrowRight, 1)] {
            if pressed(key) {
                self.cursor = Some(match self.cursor {
                    None => MIDDLE,
                    Some(cursor) => cursor.saturating_add_signed(step).min(COLS - 1),
                });
            }
        }
        if pressed(Key::Home) {
            self.cursor = Some(0);
        }
        if pressed(Key::End) {
            self.cursor = Some(COLS - 1);
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            match self.cursor {
                _ if self.result_shows() => self.act(Action::NewGame),
                None => self.cursor = Some(MIDDLE),
                Some(cursor) => self.try_drop(cursor),
            }
        }
        for (col, key) in DIGITS.into_iter().enumerate() {
            if pressed(key) {
                self.cursor = Some(col);
                self.try_drop(col);
            }
        }
        if pressed(Key::N) {
            self.act(Action::NewGame);
        }
    }

    // Time

    /// Moves the animations on, and lets the computer play. Returns whether
    /// anything is still changing.
    fn animate(&mut self, seconds: f32) -> bool {
        let board = self.state.board;
        for (row, spaces) in board.iter().enumerate() {
            for (col, &space) in spaces.iter().enumerate() {
                let seen = self.seen[row][col];
                let age = &mut self.disc_ages[row][col];
                *age = match (space, *age) {
                    (None, _) => None,
                    (disc, Some(age)) if disc == seen => Some(age + seconds),
                    (disc, None) if disc == seen => Some(1.0),
                    _ => Some(0.0),
                };
            }
        }
        self.seen = board;

        let lit = self.lit();
        for row in 0..ROWS {
            for col in 0..COLS {
                let is_lit = lit.contains(&Cell { col: col as i32, row: row as i32 });
                let age = &mut self.lit_ages[row][col];
                *age = if is_lit { Some(age.map_or(0.0, |age| age + seconds)) } else { None };
            }
        }
        self.won_for = if self.winner().is_some() { self.won_for + seconds } else { 0.0 };
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };

        let playable = self.next_disc().is_some();
        let landings = self.landings();
        let mut fading = false;
        for (col, landing) in landings.iter().enumerate() {
            let open = landing.is_some();
            let hover = playable && open && self.hovered == Some(col) && self.cursor.is_none();
            let ghost = playable && open && self.cursor.or(self.hovered) == Some(col);
            let (hover_before, ghost_before) = (self.hover_fade[col], self.ghost_fade[col]);
            self.hover_fade[col] = approach(hover_before, if hover { 1.0 } else { 0.0 }, seconds / 0.16);
            self.ghost_fade[col] = approach(ghost_before, if ghost { 1.0 } else { 0.0 }, seconds / 0.12);
            fading |= self.hover_fade[col] != hover_before || self.ghost_fade[col] != ghost_before;
        }
        let numbers_before = self.numbers_fade;
        self.numbers_fade = approach(numbers_before, if playable && self.cursor.is_some() { 1.0 } else { 0.0 }, seconds / 0.12);
        fading |= self.numbers_fade != numbers_before;

        let thinking = self.think(seconds);
        let falling = self.disc_ages.iter().flatten().flatten().any(|&age| age < 0.5);
        let lighting = self.lit_ages.iter().flatten().flatten().any(|&age| age < 0.35);
        let waiting = (self.winner().is_some() && self.won_for < 0.35) || (self.is_over() && self.over_for <= RESULT_DELAY + 0.05);
        fading || thinking || falling || lighting || waiting
    }

    /// The computer works out its column at once, so that an error in a step
    /// shows straight away, and plays it a moment later. Returns whether it's
    /// still thinking.
    fn think(&mut self, seconds: f32) -> bool {
        let board = self.state.board;
        if !self.is_computers_turn() {
            self.plan_for = None;
            return false;
        }
        if self.plan_for != Some(board) {
            self.plan_for = Some(board);
            self.plan = state::computer_move(&self.rules, &board, self.state.level, self.random.next_f64());
            self.thinking = 0.0;
        }
        self.thinking += seconds;
        if self.stuck_on == Some(board) {
            return false;
        }
        if self.thinking < COMPUTER_DELAY {
            return true;
        }
        if let Some(col) = self.plan.filter(|&col| col < COLS) {
            let before = self.state;
            self.drop(col);
            if self.state != before {
                return true;
            }
        }
        self.stuck_on = Some(board);
        false
    }

    // Drawing

    fn draw_board(&self, painter: &Painter) {
        let board = self.state.board;
        let next = self.next_disc();
        let has_winner = self.winner().is_some();
        let landings = self.landings();
        let fade = if has_winner { 1.0 - 0.7 * (self.won_for / 0.3).min(1.0) } else { 1.0 };
        let mut falling = Vec::new();
        for col in 0..COLS {
            for (row, spaces) in board.iter().enumerate() {
                let rect = self.space_rect(col, row);
                let space = spaces[col];
                let lit = self.lit_ages[row][col];
                let mut background = theme::mix(SPACE, SPACE_HOVER, self.hover_fade[col]);
                let mut face = rect;
                if let (Some(age), Some(disc)) = (lit, space) {
                    let grow = theme::ease_out(age / 0.32);
                    background = theme::mix(background, theme::mix(background, colors(disc).0, 0.45), grow);
                    face = Rect::from_center_size(rect.center(), rect.size() * (0.88 + 0.12 * grow));
                }
                painter.rect_filled(face, face.width().min(face.height()) * 0.22, background);
                let size = rect.width().min(rect.height());
                if let Some(disc) = space {
                    let opacity = if has_winner && lit.is_none() { fade } else { 1.0 };
                    let height = fall_height(self.disc_ages[row][col].unwrap_or(1.0), row, (row + 1) as f32 * (rect.height() + GAP), rect.height());
                    if height > 0.0 {
                        falling.push((col, disc, rect.center() - vec2(0.0, height), size, lit.is_some()));
                    } else {
                        draw_disc(painter, disc, rect.center(), size, opacity, background, lit.is_some());
                    }
                } else if let Some(next) = next
                    && landings[col] == Some(row)
                {
                    draw_disc(painter, next, rect.center(), size, 0.4 * self.ghost_fade[col], background, false);
                }
                if landings[col] == Some(row) && self.numbers_fade > 0.0 {
                    let color = theme::mix(background, NUMBER, self.numbers_fade);
                    painter.text(rect.center(), Align2::CENTER_CENTER, (col + 1).to_string(), ui::bold(17.0), color);
                }
            }
        }
        // New discs fall from above the board, so they show only inside their column.
        for (col, disc, center, size, lit) in falling {
            let clip = self.column_rect(col).expand(2.0).intersect(self.board_rect.expand(2.0));
            draw_disc(&painter.with_clip_rect(clip), disc, center, size, 1.0, SPACE, lit);
        }
        if let Some(cursor) = self.cursor {
            ui::outline(painter, self.column_rect(cursor).expand(1.0), 12.0, 3.0, theme::WHITE);
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);

        // Sizes: the board gets whatever room the header, the readout and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let below = 10.0 + 52.0 + 40.0 + 12.0 + 40.0;
        let room = area.bottom() - (area.top() + 66.0 + 14.0 + 10.0) - below;
        let width = (room * COLS as f32 / ROWS as f32).min(area.width() - 20.0).clamp(280.0, MAX_WIDTH).floor();
        let column_width = (width + 20.0).max(480.0);
        let column = Rect::from_min_size(pos2(area.center().x - column_width / 2.0, area.top()), vec2(column_width, area.height()));

        let score = self.state.tally[state::opponent_of(self.state.players, self.state.level) as usize];
        let one = self.state.players == 1;
        let red = |painter: &Painter, rect: Rect| draw_disc(painter, Disc::Red, rect.center(), rect.width(), 1.0, theme::PAGE, false);
        let yellow = |painter: &Painter, rect: Rect| draw_disc(painter, Disc::Yellow, rect.center(), rect.width(), 1.0, theme::PAGE, false);
        let stats = [
            ui::Stat::new(if one { "Wins" } else { "Red wins" }, score.red.to_string()).icon(15.0, &red),
            ui::Stat::new(if one { "Losses" } else { "Yellow wins" }, score.yellow.to_string()).icon(15.0, &yellow),
            ui::Stat::new("Draws", score.draws.to_string()),
        ];
        let top = ui::header_stats(ui, column, "Four in a Row", &stats) + 14.0;
        let board = Rect::from_min_size(pos2(column.center().x - width / 2.0, top + 10.0), vec2(width, (width * ROWS as f32 / COLS as f32).floor()));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);
        if self.cursor.is_some() {
            ui::outline(ui.painter(), board.expand(16.0), 19.0, 3.0, theme::ACCENT);
        }

        // The mouse.
        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        self.hovered = response.hover_pos().and_then(|pos| self.column_at(pos));
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        if (moved && response.hovered()) || (ui.input(|input| input.pointer.any_pressed()) && !response.hovered()) {
            self.cursor = None;
        }
        if response.clicked()
            && !self.result_shows()
            && let Some(col) = response.interact_pointer_pos().and_then(|pos| self.column_at(pos))
        {
            self.try_drop(col);
        }
        if let Some(col) = self.hovered {
            if self.next_disc().is_some() && self.landings()[col].is_some() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if self.is_computers_turn() {
                ui.ctx().set_cursor_icon(CursorIcon::Progress);
            }
        }

        let busy = self.animate(seconds);
        self.draw_board(ui.painter());

        // The line under the board, and the choices.
        ui.painter().text(pos2(column.left(), board.bottom() + 22.0), Align2::LEFT_TOP, self.readout(), ui::regular(16.0), theme::MUTED);
        let mut action = None;
        let (players, level) = (self.state.players, self.state.level);
        let row = Rect::from_min_size(pos2(column.left(), board.bottom() + 52.0), vec2(column.width(), 40.0));
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            if let Some(index) = ui::choice_row(ui, "Players", &["1", "2"], Some(usize::from(players) - 1), true) {
                action = Some(Action::Players(index as u8 + 1));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                let selected = LEVELS.iter().position(|&each| each == level);
                if let Some(index) = ui::choice_row(ui, "Level", &LEVELS.map(level_name), selected, players == 1) {
                    action = Some(Action::Level(LEVELS[index]));
                }
            });
        });
        let row = row.translate(vec2(0.0, 52.0));
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)), |ui| {
            if ui::button(ui, "New game", ui::Look::Plain, true).clicked() {
                action = Some(Action::NewGame);
            }
        });

        // The end of the game.
        if self.result_shows() && ui::result_panel(ui, board, &self.title(), &[self.how()], None, None, "Play again") {
            action = Some(Action::NewGame);
        }

        if let Some(action) = action {
            self.act(action);
        }
        if busy {
            ui.ctx().request_repaint();
        }
    }
}
