//! Tic-Tac-Toe on the screen: the board, the tally, the choices and the computer.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::f32::consts::{FRAC_PI_2, TAU};

use kit::egui::epaint::PathShape;
use kit::egui::{
    Align, Align2, Color32, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Stroke, Ui,
    UiBuilder, Vec2, pos2, vec2,
};
use kit::{Random, theme, ui};

use crate::describe::{line_name, square_name};
use crate::model::{Board, GameState, LEVELS, Level, Mark};
use crate::{Rules, saved, state};

/// How long the computer seems to think, in seconds.
const COMPUTER_DELAY: f32 = 0.45;
/// How long the line shows before the result covers the middle.
const RESULT_DELAY: f32 = 0.9;
const SQUARE: Color32 = theme::BOARD_LINE;
const SQUARE_HOVER: Color32 = Color32::from_rgb(47, 71, 91);
const NUMBER: Color32 = Color32::from_rgb(127, 151, 170);
const GAP: f32 = 8.0;
const DIGITS: [Key; 9] = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Medium => "Medium",
        Level::Hard => "Hard",
    }
}

/// A mark's color, and the darker ink for it on a lit square.
fn colors(mark: Mark) -> (Color32, Color32) {
    match mark {
        Mark::X => (theme::RED, theme::RED_INK),
        Mark::O => (theme::BLUE, theme::BLUE_INK),
    }
}

/// value moved toward target by at most step.
fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target { (value + step).min(target) } else { (value - step).max(target) }
}

/// A line with round ends.
pub fn stroke_line(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    painter.line_segment([from, to], Stroke::new(width, color));
    painter.circle_filled(from, width / 2.0, color);
    painter.circle_filled(to, width / 2.0, color);
}

/// A ring, or the first part of one: it starts at the top and goes clockwise.
pub fn stroke_ring(painter: &Painter, center: Pos2, radius: f32, width: f32, color: Color32, amount: f32) {
    if amount >= 1.0 {
        painter.circle_stroke(center, radius, Stroke::new(width, color));
        return;
    }
    if amount <= 0.0 {
        return;
    }
    let steps = ((72.0 * amount) as usize).max(2);
    let points: Vec<Pos2> = (0..=steps)
        .map(|index| {
            let angle = -FRAC_PI_2 + TAU * amount * index as f32 / steps as f32;
            center + vec2(angle.cos(), angle.sin()) * radius
        })
        .collect();
    painter.circle_filled(points[0], width / 2.0, color);
    painter.circle_filled(points[steps], width / 2.0, color);
    painter.add(PathShape::line(points, Stroke::new(width, color)));
}

/// Draws mark in area, a square laid out as the web version's 24 x 24 picture:
/// X is a cross and O a ring, so they differ in shape, not only in color.
/// progress says how much of each stroke is drawn, from 0 to 1.
fn draw_mark(painter: &Painter, mark: Mark, area: Rect, color: Color32, progress: [f32; 2]) {
    let unit = area.width() / 24.0;
    let at = |x: f32, y: f32| area.min + vec2(x, y) * unit;
    match mark {
        Mark::X => {
            for ((from, to), amount) in [(at(6.0, 6.0), at(18.0, 18.0)), (at(18.0, 6.0), at(6.0, 18.0))].into_iter().zip(progress) {
                if amount > 0.0 {
                    stroke_line(painter, from, from + (to - from) * amount.min(1.0), 2.5 * unit, color);
                }
            }
        }
        Mark::O => stroke_ring(painter, area.center(), 6.75 * unit, 2.5 * unit, color, progress[0]),
    }
}

/// How much of each stroke of a new mark is drawn: the cross one stroke after
/// the other, the ring in one go.
fn progress(mark: Mark, age: f32) -> [f32; 2] {
    match mark {
        Mark::X => [theme::ease_out(age / 0.18), theme::ease_out((age - 0.11) / 0.18)],
        Mark::O => [theme::ease_out(age / 0.3), 1.0],
    }
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The square picked with the keyboard, or None while the mouse is used.
    cursor: Option<usize>,
    hovered: Option<usize>,
    /// The board the computer is thinking about, the square it picked, and for how long.
    plan_for: Option<Board>,
    plan: Option<usize>,
    thinking: f32,
    /// The board on which the computer found no square to play, if any.
    stuck_on: Option<Board>,
    // Animations: how long ago each square got its mark or lit up, and the fades.
    seen: Board,
    mark_ages: [Option<f32>; 9],
    lit_ages: [Option<f32>; 9],
    hover_fade: [f32; 9],
    ghost_fade: [f32; 9],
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
            seen: [None; 9],
            mark_ages: [None; 9],
            lit_ages: [None; 9],
            hover_fade: [0.0; 9],
            ghost_fade: [0.0; 9],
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

    /// Where each square was drawn last time.
    pub fn square_rects(&self) -> [Rect; 9] {
        let size = (self.board_rect.width() - 2.0 * GAP) / 3.0;
        std::array::from_fn(|square| {
            let min = self.board_rect.min + vec2((square % 3) as f32, (square / 3) as f32) * (size + GAP);
            Rect::from_min_size(min, vec2(size, size))
        })
    }

    fn square_at(&self, pos: Pos2) -> Option<usize> {
        self.square_rects().iter().position(|rect| rect.contains(pos))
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

    pub fn place(&mut self, square: usize) {
        let before = self.state;
        self.state = state::place(&self.rules, &self.state, square);
        if self.state.tally != before.tally {
            saved::save_tally(&self.state.tally);
        }
    }

    fn try_place(&mut self, square: usize) {
        if self.next_mark().is_some() {
            self.place(square);
        }
    }

    // What the board says

    fn winner(&self) -> Option<Mark> {
        (self.rules.winner)(&self.state.board)
    }

    fn is_over(&self) -> bool {
        state::is_over(&self.rules, &self.state.board)
    }

    fn is_computers_turn(&self) -> bool {
        self.state.players == 1 && !self.is_over() && (self.rules.next_mark)(&self.state.board) == Mark::O
    }

    /// The mark a click places now, or None while clicks do nothing.
    fn next_mark(&self) -> Option<Mark> {
        if self.is_over() || self.is_computers_turn() { None } else { Some((self.rules.next_mark)(&self.state.board)) }
    }

    fn result_shows(&self) -> bool {
        self.is_over() && self.over_for > RESULT_DELAY
    }

    /// "You" and "The computer" with 1 player, "X" and "O" with 2.
    fn name_of(&self, mark: Mark) -> String {
        match (self.state.players, mark) {
            (2, _) => format!("{mark:?}"),
            (_, Mark::X) => "You".into(),
            (_, Mark::O) => "The computer".into(),
        }
    }

    fn title(&self) -> String {
        match (self.winner(), self.state.players) {
            (None, _) => "It’s a draw".into(),
            (Some(won), 2) => format!("{won:?} wins!"),
            (Some(Mark::X), _) => "You win!".into(),
            (Some(Mark::O), _) => "The computer wins".into(),
        }
    }

    fn how(&self) -> String {
        let lines = state::lit_lines(&self.rules, &self.state.board);
        match (self.winner(), lines.first()) {
            (Some(_), Some(&line)) => format!("Three {}.", line_name(line)),
            _ => "Nobody got three in a row.".into(),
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
            if (self.rules.empty_squares)(board).is_empty() {
                return "The computer can’t find a free square.".into();
            }
            return "The computer can’t decide where to play.".into();
        }
        let Some((last, mark)) = self.state.last_move.and_then(|last| board.get(last).copied().flatten().map(|mark| (last, mark))) else {
            return if self.state.players == 1 { "You play X. Pick a square.".into() } else { "X begins.".into() };
        };
        let took = format!("{} took the {}.", self.name_of(mark), square_name(last));
        if self.state.players == 1 { took } else { format!("{took} {:?}’s turn.", (self.rules.next_mark)(board)) }
    }

    fn readout(&self) -> String {
        let mut focused = String::new();
        if let (Some(cursor), Some(_)) = (self.cursor, self.next_mark()) {
            let name = square_name(cursor);
            let mark = self.state.board[cursor].map_or("free".to_owned(), |mark| format!("{mark:?}"));
            focused = format!("{}{}: {mark}. ", name[..1].to_uppercase(), &name[1..]);
        }
        focused + &self.describe_turn()
    }

    // Input

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, (dx, dy)) in [(Key::ArrowLeft, (-1, 0)), (Key::ArrowRight, (1, 0)), (Key::ArrowUp, (0, -1)), (Key::ArrowDown, (0, 1))] {
            if pressed(key) {
                self.cursor = Some(match self.cursor {
                    None => 4,
                    Some(cursor) => {
                        let col = (cursor as i32 % 3 + dx).clamp(0, 2);
                        let row = (cursor as i32 / 3 + dy).clamp(0, 2);
                        (row * 3 + col) as usize
                    }
                });
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            match self.cursor {
                _ if self.result_shows() => self.act(Action::NewGame),
                None => self.cursor = Some(4),
                Some(cursor) => self.try_place(cursor),
            }
        }
        for (square, key) in DIGITS.into_iter().enumerate() {
            if pressed(key) {
                self.cursor = Some(square);
                self.try_place(square);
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
        for ((age, mark), seen) in self.mark_ages.iter_mut().zip(board).zip(self.seen) {
            *age = match (mark, *age) {
                (None, _) => None,
                (mark, Some(age)) if mark == seen => Some(age + seconds),
                _ => Some(0.0),
            };
        }
        self.seen = board;

        let mut lit = [false; 9];
        for line in state::lit_lines(&self.rules, &board) {
            for square in line {
                lit[square] = true;
            }
        }
        for (age, lit) in self.lit_ages.iter_mut().zip(lit) {
            *age = if lit { Some(age.map_or(0.0, |age| age + seconds)) } else { None };
        }
        self.won_for = if self.winner().is_some() { self.won_for + seconds } else { 0.0 };
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };

        let playable = self.next_mark().is_some();
        let mut fading = false;
        for (square, mark) in board.into_iter().enumerate() {
            let empty = mark.is_none();
            let hover = playable && empty && self.hovered == Some(square) && self.cursor.is_none();
            let ghost = playable && empty && self.cursor.or(self.hovered) == Some(square);
            let (hover_before, ghost_before) = (self.hover_fade[square], self.ghost_fade[square]);
            self.hover_fade[square] = approach(hover_before, if hover { 1.0 } else { 0.0 }, seconds / 0.16);
            self.ghost_fade[square] = approach(ghost_before, if ghost { 1.0 } else { 0.0 }, seconds / 0.12);
            fading |= self.hover_fade[square] != hover_before || self.ghost_fade[square] != ghost_before;
        }
        let numbers_before = self.numbers_fade;
        self.numbers_fade = approach(numbers_before, if self.cursor.is_some() { 1.0 } else { 0.0 }, seconds / 0.12);
        fading |= self.numbers_fade != numbers_before;

        let thinking = self.think(seconds);
        let drawing = self.mark_ages.iter().flatten().any(|&age| age < 0.45) || self.lit_ages.iter().flatten().any(|&age| age < 0.3);
        let waiting = (self.winner().is_some() && self.won_for < 0.35) || (self.is_over() && self.over_for <= RESULT_DELAY + 0.05);
        fading || thinking || drawing || waiting
    }

    /// The computer works out its square at once, so that an error in a step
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
        if let Some(square) = self.plan.filter(|&square| square < 9) {
            let before = self.state;
            self.place(square);
            if self.state != before {
                return true;
            }
        }
        self.stuck_on = Some(board);
        false
    }

    // Drawing

    fn draw_squares(&self, painter: &Painter) {
        let board = self.state.board;
        let next = self.next_mark();
        let has_winner = self.winner().is_some();
        for (square, rect) in self.square_rects().into_iter().enumerate() {
            let mark = board[square];
            let mut background = theme::mix(SQUARE, SQUARE_HOVER, self.hover_fade[square]);
            let mut face = rect;
            let mut ink = None;
            if let (Some(age), Some(mark)) = (self.lit_ages[square], mark) {
                let (fill, mark_ink) = colors(mark);
                let grow = theme::ease_out(age / 0.28);
                background = theme::mix(background, fill, grow);
                face = Rect::from_center_size(rect.center(), rect.size() * (0.9 + 0.1 * grow));
                ink = Some(mark_ink);
            }
            let radius = face.width() * 0.14;
            painter.rect_filled(face, radius, background);
            if self.cursor == Some(square) {
                ui::outline(painter, rect.expand(2.0), radius + 2.0, 3.0, theme::WHITE);
            }

            let area = Rect::from_center_size(face.center(), face.size() * 0.74);
            if let Some(mark) = mark {
                let mut color = ink.unwrap_or(colors(mark).0);
                if has_winner && self.lit_ages[square].is_none() {
                    color = theme::mix(background, color, 1.0 - 0.7 * (self.won_for / 0.3).min(1.0));
                }
                draw_mark(painter, mark, area, color, progress(mark, self.mark_ages[square].unwrap_or(1.0)));
            } else if let Some(next) = next
                && self.ghost_fade[square] > 0.0
            {
                draw_mark(painter, next, area, theme::mix(background, colors(next).0, 0.35 * self.ghost_fade[square]), [1.0, 1.0]);
            }
            if mark.is_none() && self.numbers_fade > 0.0 {
                let at = rect.min + vec2(rect.width() * 0.1, rect.height() * 0.07);
                painter.text(at, Align2::LEFT_TOP, (square + 1).to_string(), ui::bold(15.0), theme::mix(background, NUMBER, self.numbers_fade));
            }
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
        let size = (area.bottom() - (area.top() + 66.0 + 14.0 + 10.0) - below).min(area.width() - 20.0).clamp(150.0, 460.0).floor();
        let column = Rect::from_min_size(pos2(area.center().x - size / 2.0 - 10.0, area.top()), vec2(size + 20.0, area.height()));

        let score = self.state.tally[state::opponent_of(self.state.players, self.state.level) as usize];
        let one = self.state.players == 1;
        let stats = [
            (if one { "Wins" } else { "X wins" }, score.x.to_string()),
            (if one { "Losses" } else { "O wins" }, score.o.to_string()),
            ("Draws", score.draws.to_string()),
        ];
        let top = ui::header(ui, column, "Tic-Tac-Toe", &stats) + 14.0;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 10.0), vec2(size, size));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);
        if self.cursor.is_some() {
            ui::outline(ui.painter(), board.expand(16.0), 19.0, 3.0, theme::ACCENT);
        }

        // The mouse.
        let response = ui.interact(board.expand(10.0), ui.id().with("board"), Sense::click());
        self.hovered = response.hover_pos().and_then(|pos| self.square_at(pos));
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        if (moved && response.hovered()) || (ui.input(|input| input.pointer.any_pressed()) && !response.hovered()) {
            self.cursor = None;
        }
        if response.clicked()
            && let Some(square) = response.interact_pointer_pos().and_then(|pos| self.square_at(pos))
        {
            self.try_place(square);
        }
        if let Some(square) = self.hovered {
            if self.next_mark().is_some() && self.state.board[square].is_none() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if self.is_computers_turn() {
                ui.ctx().set_cursor_icon(CursorIcon::Progress);
            }
        }

        let busy = self.animate(seconds);
        self.draw_squares(ui.painter());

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
