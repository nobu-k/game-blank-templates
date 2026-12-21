//! Dots and Boxes on the screen: the board, the score, the choices and the
//! computer. Every rule comes from self.rules, so this runs on a learner's
//! functions too.

use std::collections::HashMap;

use kit::egui::{
    self, Align, Color32, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, Response, Sense, Stroke, Ui,
    UiBuilder, Vec2, pos2, vec2,
};
use kit::{Random, theme, ui};

use crate::describe::{box_count, line_name, player_name};
use crate::drawing::owner_at;
use crate::geometry::{Arrow, boxes_for, ends_of, line_after_key, on_board};
use crate::model::{Box, Dir, LEVELS, Level, Line, Match, Player, Point, SIZES};
use crate::{Rules, saved, state};

/// How long the computer seems to think, in seconds.
const COMPUTER_DELAY: f32 = 0.5;
/// How long the last line shows before the result covers the board.
const RESULT_DELAY: f32 = 0.5;
/// Board units, as in the web version: one box is 100 wide, with some room
/// around the outer dots.
const UNIT: f32 = 100.0;
const PAD: f32 = 34.0;
/// Where the keyboard cursor starts: the top left line.
const FIRST_LINE: Line = Line { dir: Dir::Across, col: 0, row: 0 };
/// The web version's --white: the dots, and lines nobody owns.
pub const DOT: Color32 = Color32::from_rgb(242, 245, 247);

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Medium => "Medium",
    }
}

/// A player's color, and the darker ink for the symbol on it.
fn colors(player: Player) -> (Color32, Color32) {
    match player {
        Player::Blue => (theme::BLUE, theme::BLUE_INK),
        Player::Red => (theme::RED, theme::RED_INK),
    }
}

/// A straight line across or down with round ends.
pub fn capsule(painter: &Painter, from: Pos2, to: Pos2, width: f32, color: Color32) {
    painter.rect_filled(Rect::from_two_pos(from, to).expand(width / 2.0), width / 2.0, color);
}

/// A player's symbol, laid out as the web version's 24 x 24 picture scaled
/// to size: a circle for blue and a triangle for red, so color is never the
/// only cue.
fn symbol(painter: &Painter, player: Player, color: Color32, center: Pos2, size: f32) {
    let unit = size / 24.0;
    match player {
        Player::Blue => {
            painter.circle_filled(center, 7.0 * unit, color);
        }
        Player::Red => {
            let points = [(12.0, 4.5), (20.5, 19.0), (3.5, 19.0)].map(|(x, y)| center + vec2(x - 12.0, y - 12.0) * unit);
            painter.add(egui::Shape::convex_polygon(points.to_vec(), color, Stroke::NONE));
        }
    }
}

/// A player's symbol on a square in their color, for the names at the top.
fn badge(painter: &Painter, player: Player, rect: Rect) {
    let (fill, ink) = colors(player);
    painter.rect_filled(rect, rect.width() * 5.0 / 24.0, fill);
    symbol(painter, player, ink, rect.center(), rect.width() * 0.65);
}

/// Who put the cursor on a line.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Source {
    Mouse,
    Keyboard,
}

enum Action {
    Players(u8),
    Level(Level),
    Size(i32),
    NewGame,
}

pub struct App {
    rules: Rules,
    random: Random,
    current: Match,
    /// Counts the matches started, so that a game is known by this and its number of moves.
    started: u64,
    /// The line the pointer or the keyboard is on, and which of them put it there.
    cursor: Option<(Line, Source)>,
    /// The game the computer is thinking about, the line it picked, and for how long.
    plan_for: Option<(u64, usize)>,
    plan: Option<Line>,
    thinking: f32,
    /// The game in which the computer found no line to draw, if any.
    stuck_on: Option<(u64, usize)>,
    // Animations: how long ago each line was drawn and each box taken.
    line_ages: Vec<f32>,
    box_ages: HashMap<Box, f32>,
    seen_owners: HashMap<Box, Player>,
    clock: f32,
    over_for: f32,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let (players, level, size) = saved::load_options();
        App {
            rules,
            random: Random::new(),
            current: state::start_match(players, level, size),
            started: 0,
            cursor: None,
            plan_for: None,
            plan: None,
            thinking: 0.0,
            stuck_on: None,
            line_ages: Vec::new(),
            box_ages: HashMap::new(),
            seen_owners: HashMap::new(),
            clock: 0.0,
            over_for: 0.0,
            board_rect: Rect::NOTHING,
        }
    }

    /// The match being played: its options, its game and its moves.
    pub fn current(&self) -> &Match {
        &self.current
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// Where a point on the board, in board units, is on the screen.
    fn to_screen(&self, x: f32, y: f32) -> Pos2 {
        let scale = self.board_rect.width() / (self.current.game.size as f32 * UNIT + 2.0 * PAD);
        self.board_rect.min + vec2(x + PAD, y + PAD) * scale
    }

    /// Where the middle of a line is on the screen.
    pub fn line_center(&self, line: Line) -> Pos2 {
        let (from, to) = ends_of(line);
        self.to_screen((from.x + to.x) as f32 / 2.0 * UNIT, (from.y + to.y) as f32 / 2.0 * UNIT)
    }

    /// The line closest to a position on the screen, by the learner's nearest_line.
    fn line_at(&self, pos: Pos2) -> Option<Line> {
        let size = self.current.game.size;
        let span = f64::from(size) * f64::from(UNIT) + 2.0 * f64::from(PAD);
        let rect = self.board_rect;
        // Kept on the board, and just short of its right and bottom edges.
        let to_board = |offset: f32, length: f32| {
            ((f64::from(offset) / f64::from(length) * span - f64::from(PAD)) / f64::from(UNIT)).max(0.0).min(f64::from(size) - 0.001)
        };
        let point = Point { x: to_board(pos.x - rect.left(), rect.width()), y: to_board(pos.y - rect.top(), rect.height()) };
        let line = (self.rules.nearest_line)(point);
        on_board(line, size).then_some(line)
    }

    // Actions

    fn act(&mut self, action: Action) {
        self.current = match action {
            Action::Players(players) => state::choose_players(&self.current, players),
            Action::Level(level) => state::choose_level(&self.current, level),
            Action::Size(size) => state::choose_size(&self.current, size),
            Action::NewGame => state::new_match(&self.current),
        };
        self.started += 1;
        saved::save_options(self.current.players, self.current.level, self.current.size);
    }

    /// Draws line for the player whose turn it is, if they may.
    fn try_draw(&mut self, line: Line) {
        if self.next_player().is_some() && !(self.rules.is_drawn)(&self.current.game.lines, line) {
            self.current = state::draw(&self.rules, &self.current, line);
        }
    }

    // What the board says

    /// The game is known by the match it belongs to and how many lines were drawn in it.
    fn game_id(&self) -> (u64, usize) {
        (self.started, self.current.moves.len())
    }

    fn is_over(&self) -> bool {
        (self.rules.is_over)(&self.current.game)
    }

    fn is_computers_turn(&self) -> bool {
        self.current.players == 1 && !self.is_over() && self.current.game.turn == Player::Red
    }

    /// The player whose line a click draws now, or None while clicks do nothing.
    fn next_player(&self) -> Option<Player> {
        if self.is_over() || self.is_computers_turn() { None } else { Some(self.current.game.turn) }
    }

    fn result_shows(&self) -> bool {
        self.is_over() && self.over_for > RESULT_DELAY
    }

    /// The cursor's line, if it's on this board. It may come from another
    /// board size, or from a line the learner's nearest_line put off the board.
    fn active(&self) -> Option<Line> {
        self.cursor.map(|(line, _)| line).filter(|&line| on_board(line, self.current.game.size))
    }

    /// The line a click or Enter would draw now, shown faintly.
    fn preview(&self) -> Option<Line> {
        self.active().filter(|&line| self.next_player().is_some() && !(self.rules.is_drawn)(&self.current.game.lines, line))
    }

    /// The boxes nobody owns yet with three sides drawn: whoever draws the fourth takes them.
    fn open_boxes(&self) -> Vec<Box> {
        let game = &self.current.game;
        boxes_for(game.size)
            .into_iter()
            .filter(|&b| owner_at(&game.owners, b.row, b.col).is_none() && (self.rules.sides_drawn)(&game.lines, b) == 3)
            .collect()
    }

    /// "You" and "The computer" with 1 player, "Blue" and "Red" with 2.
    fn name_of(&self, player: Player) -> &'static str {
        match (self.current.players, player) {
            (2, _) => player_name(player),
            (_, Player::Blue) => "You",
            (_, Player::Red) => "The computer",
        }
    }

    fn title(&self) -> String {
        match (state::winner_of(&self.rules, &self.current.game), self.current.players) {
            (None, _) => "It’s a draw".into(),
            (Some(won), 2) => format!("{} wins!", player_name(won)),
            (Some(Player::Blue), _) => "You win!".into(),
            (Some(Player::Red), _) => "The computer wins".into(),
        }
    }

    fn describe_turn(&self) -> String {
        let game = &self.current.game;
        let one = self.current.players == 1;
        if self.is_over() {
            let scores = (self.rules.scores)(&game.owners);
            let title = self.title();
            return format!("{title}{} {} to {}.", if title.ends_with('!') { "" } else { "." }, scores.blue, scores.red);
        }
        let turn = state::last_turn(&self.current.moves);
        let taken: usize = turn.iter().map(|each| each.taken).sum();
        let mover = turn.first().map(|each| each.player);
        let goes_again = mover == Some(game.turn);

        if self.is_computers_turn() {
            if self.stuck_on == Some(self.game_id()) {
                return "The computer can’t find a line to draw.".into();
            }
            if goes_again && taken > 0 {
                return format!("The computer took {} and goes again…", box_count(taken));
            }
            return "The computer is thinking…".into();
        }
        let Some(mover) = mover else {
            return if one { "You begin: draw a line between two dots.".into() } else { "Blue begins: draw a line between two dots.".into() };
        };
        if goes_again {
            return if one {
                format!("You took {}. Draw again.", box_count(taken))
            } else {
                format!("{} took {} and goes again.", self.name_of(mover), box_count(taken))
            };
        }
        let before = if taken > 0 { format!("{} took {}. ", self.name_of(mover), box_count(taken)) } else { String::new() };
        if one { format!("{before}Your turn.") } else { format!("{before}{}’s turn.", player_name(game.turn)) }
    }

    pub fn readout(&self) -> String {
        let mut focused = String::new();
        if let (Some(line), Some((_, Source::Keyboard))) = (self.active(), self.cursor) {
            let drawn = if (self.rules.is_drawn)(&self.current.game.lines, line) { "drawn" } else { "free" };
            focused = format!("{}: {drawn}. ", line_name(line));
        }
        focused + &self.describe_turn()
    }

    // Input

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let size = self.current.game.size;
        for (key, arrow) in [(Key::ArrowLeft, Arrow::Left), (Key::ArrowRight, Arrow::Right), (Key::ArrowUp, Arrow::Up), (Key::ArrowDown, Arrow::Down)] {
            if pressed(key) {
                let line = self.active().map_or(FIRST_LINE, |active| line_after_key(active, arrow, size));
                self.cursor = Some((line, Source::Keyboard));
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            if self.result_shows() {
                self.act(Action::NewGame);
            } else if let Some(active) = self.active() {
                self.try_draw(active);
                self.cursor = Some((active, Source::Keyboard));
            } else {
                self.cursor = Some((FIRST_LINE, Source::Keyboard));
            }
        }
        if pressed(Key::N) {
            self.act(Action::NewGame);
        }
    }

    fn handle_mouse(&mut self, ui: &Ui, response: &Response) {
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        if let Some(pos) = response.hover_pos() {
            if moved {
                self.cursor = self.line_at(pos).map(|line| (line, Source::Mouse));
            }
        } else if matches!(self.cursor, Some((_, Source::Mouse))) {
            self.cursor = None;
        }
        if ui.input(|input| input.pointer.any_pressed()) && !response.hovered() && matches!(self.cursor, Some((_, Source::Keyboard))) {
            self.cursor = None;
        }
        if response.clicked()
            && !self.result_shows()
            && let Some(line) = response.interact_pointer_pos().and_then(|pos| self.line_at(pos))
        {
            self.try_draw(line);
        }
        if response.hovered() {
            if self.next_player().is_some() {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if self.is_computers_turn() {
                ui.ctx().set_cursor_icon(CursorIcon::Progress);
            }
        }
    }

    // Time

    /// Moves the animations on, and lets the computer play. Returns whether
    /// anything is still changing.
    fn animate(&mut self, seconds: f32) -> bool {
        self.clock += seconds;
        let game = &self.current.game;
        // Lines are only ever added, or all taken away for a new game.
        self.line_ages.truncate(game.lines.len());
        self.line_ages.resize(game.lines.len(), 0.0);
        for age in &mut self.line_ages {
            *age += seconds;
        }
        let owners: HashMap<Box, Player> =
            boxes_for(game.size).into_iter().filter_map(|b| owner_at(&game.owners, b.row, b.col).map(|owner| (b, owner))).collect();
        self.box_ages = owners
            .iter()
            .map(|(&b, &owner)| {
                let age = if self.seen_owners.get(&b) == Some(&owner) { self.box_ages.get(&b).copied().unwrap_or(0.0) } else { 0.0 };
                (b, age + seconds)
            })
            .collect();
        self.seen_owners = owners;
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };

        let thinking = self.think(seconds);
        let drawing = self.line_ages.iter().any(|&age| age < 0.25) || self.box_ages.values().any(|&age| age < 0.35);
        let glowing = !self.open_boxes().is_empty();
        let waiting = self.is_over() && self.over_for <= RESULT_DELAY + 0.05;
        thinking || drawing || glowing || waiting
    }

    /// The computer works out its line at once, so that an error in a step
    /// shows straight away, and draws it a moment later. Returns whether it's
    /// still thinking.
    fn think(&mut self, seconds: f32) -> bool {
        let id = self.game_id();
        if !self.is_computers_turn() {
            self.plan_for = None;
            return false;
        }
        if self.plan_for != Some(id) {
            self.plan_for = Some(id);
            self.plan = state::computer_line(&self.rules, &self.current.game, self.current.level, self.random.next_f64());
            self.thinking = 0.0;
        }
        self.thinking += seconds;
        if self.stuck_on == Some(id) {
            return false;
        }
        if self.thinking < COMPUTER_DELAY {
            return true;
        }
        let game = &self.current.game;
        if let Some(line) = self.plan.filter(|&line| on_board(line, game.size) && !(self.rules.is_drawn)(&game.lines, line)) {
            let before = self.current.moves.len();
            self.current = state::draw(&self.rules, &self.current, line);
            if self.current.moves.len() != before {
                return true;
            }
        }
        self.stuck_on = Some(id);
        false
    }

    // Drawing

    fn draw_board(&self, painter: &Painter) {
        let game = &self.current.game;
        let size = game.size;
        let scale = self.board_rect.width() / (size as f32 * UNIT + 2.0 * PAD);
        let at = |x: f32, y: f32| self.board_rect.min + vec2(x + PAD, y + PAD) * scale;
        let dot = |point: Point| at(point.x as f32 * UNIT, point.y as f32 * UNIT);
        let next = self.next_player();
        let preview = self.preview();
        let preview_boxes = preview.map(|line| (self.rules.completed_by)(&game.lines, line, size)).unwrap_or_default();

        // Boxes: a player's color and symbol, or faintly lit with three sides.
        let phase = (self.clock % 2.8) / 1.4;
        let glow = 0.07 + 0.09 * theme::ease_in_out(if phase <= 1.0 { phase } else { 2.0 - phase });
        let open = self.open_boxes();
        for b in boxes_for(size) {
            let face = Rect::from_min_size(at(b.col as f32 * UNIT + 13.0, b.row as f32 * UNIT + 13.0), vec2(74.0, 74.0) * scale);
            if let Some(owner) = owner_at(&game.owners, b.row, b.col) {
                let grow = theme::ease_out(self.box_ages.get(&b).copied().unwrap_or(1.0) / 0.32);
                let (fill, ink) = colors(owner);
                let scaled = 0.6 + 0.4 * grow;
                let claimed = Rect::from_center_size(face.center(), face.size() * scaled);
                painter.rect_filled(claimed, 9.0 * scale * scaled, theme::mix(theme::BOARD, fill, grow));
                symbol(painter, owner, theme::mix(theme::BOARD, ink, grow), claimed.center(), 48.0 * scale * scaled);
                continue;
            }
            let mut background = theme::BOARD;
            if open.contains(&b) {
                background = theme::mix(theme::BOARD, Color32::WHITE, glow);
                painter.rect_filled(face, 9.0 * scale, background);
            }
            if let Some(next) = next
                && preview_boxes.contains(&b)
            {
                symbol(painter, next, theme::mix(background, colors(next).0, 0.6), face.center(), 48.0 * scale);
            }
        }

        // Faint dashes where lines can go.
        let slot = theme::mix(theme::BOARD, Color32::WHITE, 0.16);
        for line in (self.rules.all_lines)(size) {
            if !on_board(line, size) || (self.rules.is_drawn)(&game.lines, line) {
                continue;
            }
            let (from, to) = ends_of(line);
            let (from, to) = (dot(from), dot(to));
            let step = (to - from) / UNIT;
            for dash in (0..100).step_by(12) {
                let start = from + step * dash as f32;
                capsule(painter, start, start + step * 3.0, 3.0 * scale, slot);
            }
        }

        // The keyboard cursor, also on a line that is drawn.
        if let (Some(line), Some((_, Source::Keyboard))) = (self.active(), self.cursor) {
            let (from, to) = ends_of(line);
            capsule(painter, dot(from), dot(to), 26.0 * scale, Color32::from_white_alpha(82));
        }

        // The lines, in the color of who drew them; the newest one a bit thicker.
        let drawn_by: HashMap<Line, Player> = self.current.moves.iter().map(|each| (each.line, each.player)).collect();
        let last = self.current.moves.last().map(|each| each.line);
        for (index, &line) in game.lines.iter().enumerate() {
            if !on_board(line, size) {
                continue;
            }
            let color = drawn_by.get(&line).map_or(DOT, |&player| colors(player).0);
            let grow = theme::ease_out(self.line_ages.get(index).copied().unwrap_or(1.0) / 0.22);
            let (from, to) = ends_of(line);
            let (from, to) = (dot(from), dot(to));
            let width = if Some(line) == last { 13.0 } else { 10.0 };
            capsule(painter, from, from + (to - from) * grow, width * scale, color);
        }

        if let (Some(line), Some(next)) = (preview, next) {
            let (from, to) = ends_of(line);
            capsule(painter, dot(from), dot(to), 10.0 * scale, theme::mix(theme::BOARD, colors(next).0, 0.65));
        }

        for row in 0..=size {
            for col in 0..=size {
                painter.circle_filled(at(col as f32 * UNIT, row as f32 * UNIT), 9.0 * scale, DOT);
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
        let below = 76.0 + 40.0 + 12.0 + 40.0;
        let size = (area.bottom() - (area.top() + 66.0 + 14.0 + 10.0) - below).min(area.width() - 20.0).clamp(150.0, 456.0).floor();
        let column = Rect::from_min_size(pos2(area.center().x - size / 2.0 - 10.0, area.top()), vec2(size + 20.0, area.height()));

        let scores = (self.rules.scores)(&self.current.game.owners);
        let one = self.current.players == 1;
        let turn = if self.is_over() { None } else { Some(self.current.game.turn) };
        let blue = |painter: &Painter, rect: Rect| badge(painter, Player::Blue, rect);
        let red = |painter: &Painter, rect: Rect| badge(painter, Player::Red, rect);
        let stat = |player, label, value: usize, icon| {
            let active = if turn == Some(player) { 1.0 } else { 0.0 };
            ui::Stat::new(label, value.to_string()).icon(16.0, icon).min_width(48.0).active(active)
        };
        let stats = [
            stat(Player::Blue, if one { "You" } else { "Blue" }, scores.blue, &blue as ui::Picture),
            stat(Player::Red, if one { "Computer" } else { "Red" }, scores.red, &red),
        ];
        let top = ui::header_stats(ui, column, "Dots and Boxes", &stats) + 14.0;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 10.0), vec2(size, size));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);

        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        self.handle_mouse(ui, &response);
        if matches!(self.cursor, Some((_, Source::Keyboard))) {
            ui::outline(ui.painter(), board.expand(16.0), 19.0, 3.0, theme::ACCENT);
        }

        let busy = self.animate(seconds);
        self.draw_board(ui.painter());

        // The line under the board, and the choices.
        ui::wrapped(ui.painter(), pos2(column.left(), board.bottom() + 22.0), &self.readout(), ui::regular(16.0), theme::MUTED, column.width());
        let mut action = None;
        let (players, level, boxes) = (self.current.players, self.current.level, self.current.size);
        let row = Rect::from_min_size(pos2(column.left(), board.bottom() + 76.0), vec2(column.width(), 40.0));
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
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            let names = SIZES.map(|each| format!("{each}×{each}"));
            let names = names.each_ref().map(String::as_str);
            if let Some(index) = ui::choice_row(ui, "Boxes", &names, SIZES.iter().position(|&each| each == boxes), true) {
                action = Some(Action::Size(SIZES[index]));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::button(ui, "New game", ui::Look::Plain, true).clicked() {
                    action = Some(Action::NewGame);
                }
            });
        });

        // The end of the game.
        if self.result_shows() {
            let title = self.title();
            let score = format!("{} to {}", scores.blue, scores.red);
            if ui::result_panel(ui, board, &title, &[], Some(score), None, "Play again") {
                action = Some(Action::NewGame);
            }
        }

        if let Some(action) = action {
            self.act(action);
        }
        if busy {
            ui.ctx().request_repaint();
        }
    }
}
