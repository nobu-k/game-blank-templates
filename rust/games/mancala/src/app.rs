//! Mancala on the screen: the board, the sowing, the choices and the computer.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use kit::egui::{
    Align, Align2, Color32, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
    UiBuilder, pos2, vec2,
};
use kit::{Random, theme, ui};

use crate::describe::{pit_number, player_name, stone_count};
use crate::layout;
use crate::model::{Board, Frame, FrameKind, GameState, LEVELS, Level, Match, PLAYERS, Player};
use crate::{Rules, saved, state};

/// How long the computer seems to think, in seconds.
const COMPUTER_DELAY: f32 = 0.6;
/// The most the board is scaled up to, across.
const MOST_WIDTH: f32 = 880.0;
/// Room for two lines of text under the board.
const READOUT_HEIGHT: f32 = 46.0;
/// The pale stones, the web version's --white.
pub const PALE: Color32 = Color32::from_rgb(242, 245, 247);

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Medium => "Medium",
    }
}

fn color(player: Player) -> Color32 {
    match player {
        Player::Green => theme::GREEN,
        Player::Purple => theme::PURPLE,
    }
}

fn ink(player: Player) -> Color32 {
    match player {
        Player::Green => theme::GREEN_INK,
        Player::Purple => theme::PURPLE_INK,
    }
}

/// A tray, and a tray whose player is to move.
fn tray_colors() -> (Color32, Color32) {
    (theme::mix(theme::BOARD, theme::WHITE, 0.035), theme::mix(theme::BOARD, theme::WHITE, 0.065))
}

/// Pale pebbles, in four shades that aren't either player's color.
fn shades() -> [Color32; 4] {
    [PALE, theme::mix(PALE, theme::BLUE, 0.3), theme::mix(PALE, theme::YELLOW, 0.34), theme::mix(PALE, theme::RED, 0.28)]
}

fn white(alpha: f32) -> Color32 {
    Color32::from_white_alpha((alpha * 255.0).round() as u8)
}

fn black(alpha: f32) -> Color32 {
    Color32::from_black_alpha((alpha * 255.0).round() as u8)
}

/// Slow at both ends, from 0 to 1 and back again every 2.4 seconds.
fn pulse(clock: f32) -> f32 {
    let phase = (clock / 1.2) % 2.0;
    theme::ease_in_out(if phase <= 1.0 { phase } else { 2.0 - phase })
}

/// value moved toward target by at most step.
fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target { (value + step).min(target) } else { (value - step).max(target) }
}

/// player's symbol, size wide, as the web version's 24 x 24 picture: a circle
/// 14 across for green, a diamond 17.6 across for purple.
pub fn draw_symbol(painter: &Painter, player: Player, fill: Color32, center: Pos2, size: f32) {
    let unit = size / 24.0;
    match player {
        Player::Green => {
            painter.circle_filled(center, 7.0 * unit, fill);
        }
        Player::Purple => {
            let d = 8.8 * unit;
            let points = vec![center - vec2(0.0, d), center + vec2(d, 0.0), center + vec2(0.0, d), center - vec2(d, 0.0)];
            painter.add(Shape::convex_polygon(points, fill, Stroke::NONE));
        }
    }
}

/// player's symbol on a square in their color.
pub fn draw_badge(painter: &Painter, player: Player, rect: Rect) {
    painter.rect_filled(rect, rect.width() * 5.0 / 24.0, color(player));
    draw_symbol(painter, player, ink(player), rect.center(), rect.width() * 0.65);
}

/// The ring around a pit or store, a little outside it: a circle or a stadium.
#[derive(Clone, Copy)]
enum Ring {
    Circle(Pos2, f32),
    Stadium(Rect),
}

impl Ring {
    fn points(self) -> Vec<Pos2> {
        match self {
            Ring::Circle(center, radius) => ui::circle_points(center, radius),
            Ring::Stadium(rect) => ui::stadium_points(rect),
        }
    }

    fn fill(self, painter: &Painter, fill: Color32) {
        match self {
            Ring::Circle(center, radius) => {
                painter.circle_filled(center, radius, fill);
            }
            Ring::Stadium(rect) => {
                painter.rect_filled(rect, rect.width().min(rect.height()) / 2.0, fill);
            }
        }
    }

    fn stroke(self, painter: &Painter, stroke: Stroke) {
        match self {
            Ring::Circle(center, radius) => {
                painter.circle_stroke(center, radius, stroke);
            }
            Ring::Stadium(rect) => {
                painter.rect_stroke(rect, rect.width().min(rect.height()) / 2.0, stroke, StrokeKind::Middle);
            }
        }
    }

    fn dashed(self, painter: &Painter, stroke: Stroke, dash: f32, gap: f32) {
        ui::dashed_line(painter, &self.points(), false, stroke, dash, gap);
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Source {
    Mouse,
    Keyboard,
}

/// What sowing the pit under the cursor would do.
pub struct Preview {
    pub path: Vec<usize>,
    /// Where the last stone lands, as the path shows.
    pub last: Option<usize>,
    /// The last stone lands in the player's store.
    pub again: bool,
    /// The pit across whose stones the move takes, if it captures.
    pub target: Option<usize>,
    /// How many stones the capture takes, the last one included.
    pub taken: u32,
}

/// What the rules say about the board now.
pub struct View {
    /// The picture of a move being shown, if one is.
    pub shown: Option<Frame>,
    pub board: Board,
    pub over: bool,
    /// Whose tray is lit: the player to move, or the one whose move is shown.
    pub mover: Option<Player>,
    pub is_computers_turn: bool,
    /// The player who picks a pit now, or None while nobody can.
    pub human_turn: Option<Player>,
    /// The player's own pits, left to right, the way the arrow keys go.
    pub order: Vec<usize>,
    pub playable: Vec<usize>,
    /// The pit under the cursor, if it is one of the player's own.
    pub active: Option<usize>,
    pub preview: Option<Preview>,
}

/// The pits and stores that the stones in pit go to, one per stone, as
/// next_pit says. It stops where next_pit goes nowhere.
fn path_from(rules: &Rules, board: &Board, pit: usize, player: Player) -> Vec<usize> {
    let mut path = Vec::new();
    let mut at = pit;
    for _ in 0..state::stones_in(board, pit).min(48) {
        let next = (rules.next_pit)(at, player);
        if !state::is_spot(next) || next == at {
            break;
        }
        path.push(next);
        at = next;
    }
    path
}

fn preview_of(rules: &Rules, board: &Board, pit: usize, player: Player) -> Preview {
    let path = path_from(rules, board, pit, player);
    let sowing = (rules.sow)(*board, pit, player);
    let (after, last) = (sowing.board, sowing.last);
    let lands_alone = state::own_pits(rules, player).contains(&last) && state::stones_in(&after, last) == 1;
    let across = if lands_alone { Some((rules.opposite_pit)(last)) } else { None };
    let target = across.filter(|across| state::own_pits(rules, state::other_player(player)).contains(across));
    Preview {
        last: path.last().copied(),
        again: (rules.is_extra_turn)(last, player),
        taken: target.map_or(0, |target| 1 + state::stones_in(&after, target)),
        target,
        path,
    }
}

enum Action {
    Players(u8),
    Level(Level),
    NewGame,
}

pub struct App {
    rules: Rules,
    random: Random,
    current: Match,
    /// How many moves have been played, to tell one move's pictures from the next's.
    moves: u64,
    /// The pit the cursor is on, and whether the mouse or the keyboard put it there.
    cursor: Option<(usize, Source)>,
    /// How long the current picture of a move has shown.
    frame_time: f32,
    /// The game the computer is thinking about, the pit it picked, and for how long.
    plan_for: Option<GameState>,
    plan: Option<usize>,
    thinking: f32,
    /// The game in which the computer found no pit to sow, if any.
    stuck_on: Option<GameState>,
    // Animations.
    clock: f32,
    tray_fade: [f32; 2],
    turn_fade: [f32; 2],
    seen_counts: [usize; 14],
    /// For each pit and store, the stones that just dropped in, and how long ago.
    stone_ages: Vec<Vec<(usize, f32)>>,
    taken_key: Option<(u64, usize)>,
    taken_age: f32,
    hand_from: Pos2,
    hand_to: Option<Pos2>,
    hand_age: f32,
    /// Where the mouse was last time, to tell when it moves.
    last_pointer: Option<Pos2>,
    board_rect: Rect,
    scale: f32,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let (players, level) = saved::load_options();
        App {
            rules,
            random: Random::new(),
            current: state::start_match(players, level),
            moves: 0,
            cursor: None,
            frame_time: 0.0,
            plan_for: None,
            plan: None,
            thinking: 0.0,
            stuck_on: None,
            clock: 0.0,
            tray_fade: [0.0; 2],
            turn_fade: [0.0; 2],
            seen_counts: [0; 14],
            stone_ages: vec![Vec::new(); 14],
            taken_key: None,
            taken_age: 1.0,
            hand_from: Pos2::ZERO,
            hand_to: None,
            hand_age: 1.0,
            last_pointer: None,
            board_rect: Rect::NOTHING,
            scale: 1.0,
        }
    }

    pub fn current(&self) -> &Match {
        &self.current
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// Where the middle of a pit or store was drawn last time.
    pub fn spot_center(&self, index: usize) -> Pos2 {
        self.to_screen(layout::center_of(index))
    }

    fn to_screen(&self, point: Pos2) -> Pos2 {
        self.board_rect.min + point.to_vec2() * self.scale
    }

    fn pit_at(&self, pos: Pos2) -> Option<usize> {
        layout::pit_at(pos2((pos.x - self.board_rect.left()) / self.scale, (pos.y - self.board_rect.top()) / self.scale))
    }

    // Actions

    fn act(&mut self, action: Action) {
        self.current = match action {
            Action::Players(players) => state::choose_players(&self.current, players),
            Action::Level(level) => state::choose_level(&self.current, level),
            Action::NewGame => state::new_match(&self.current),
        };
        saved::save_options(self.current.players, self.current.level);
    }

    fn sow(&mut self, pit: usize) {
        let next = state::sow_pit(&self.rules, &self.current, pit, true);
        if next != self.current {
            self.current = next;
            self.moves += 1;
        }
    }

    // What the board says

    pub fn view(&self) -> View {
        let current = &self.current;
        let game = &current.game;
        let shown = current.frames.get(current.frame).cloned();
        let board = shown.as_ref().map_or(game.board, |frame| frame.board);
        let over = state::is_over(&self.rules, &game.board);
        let mover = match (&shown, current.last_move) {
            (Some(_), Some(played)) => Some(played.player),
            _ if over => None,
            _ => Some(game.turn),
        };
        let is_computers_turn = current.players == 1 && !over && shown.is_none() && game.turn == Player::Purple;
        let human_turn = if over || shown.is_some() || is_computers_turn { None } else { Some(game.turn) };

        let mut order: Vec<usize> = human_turn.map_or(Vec::new(), |turn| state::own_pits(&self.rules, turn));
        order.retain(|&pit| !layout::is_store(pit));
        order.sort_by_key(|&pit| layout::column_of(pit));
        order.dedup();
        let playable: Vec<usize> = order.iter().copied().filter(|&pit| state::stones_in(&board, pit) > 0).collect();
        let active = self.cursor.map(|(pit, _)| pit).filter(|pit| order.contains(pit));
        let preview = match (active, human_turn) {
            (Some(pit), Some(turn)) if playable.contains(&pit) => Some(preview_of(&self.rules, &board, pit, turn)),
            _ => None,
        };
        View { shown, board, over, mover, is_computers_turn, human_turn, order, playable, active, preview }
    }

    /// The stones in a player's store, as store_of finds it.
    fn score_of(&self, board: &Board, player: Player) -> u32 {
        state::stones_in(board, (self.rules.store_of)(player))
    }

    /// "You" and "The computer" with 1 player, "Green" and "Purple" with 2.
    fn name_of(&self, player: Player) -> &'static str {
        match (self.current.players, player) {
            (2, _) => player_name(player),
            (_, Player::Green) => "You",
            (_, Player::Purple) => "The computer",
        }
    }

    fn title(&self, view: &View) -> String {
        let won = if view.over { (self.rules.winner)(&self.current.game.board) } else { None };
        match (won, self.current.players) {
            (None, _) => "It’s a draw".into(),
            (Some(won), 2) => format!("{} wins!", player_name(won)),
            (Some(Player::Green), _) => "You win!".into(),
            (Some(Player::Purple), _) => "The computer wins".into(),
        }
    }

    fn result_shows(view: &View) -> bool {
        view.over && view.shown.is_none()
    }

    fn describe_shown(&self, shown: &Frame) -> String {
        let Some(played) = self.current.last_move else { return String::new() };
        let who = self.name_of(played.player);
        match shown.kind {
            FrameKind::Capture => format!("{who} captured {}!", stone_count(played.captured)),
            FrameKind::Sweep => "One side is empty: the stones left go to their owner’s store.".into(),
            _ => {
                let sows = if who == "You" { "sow" } else { "sows" };
                format!("{who} {sows} {} from pit {}…", stone_count(played.stones), pit_number(played.pit))
            }
        }
    }

    fn describe_turn(&self, view: &View) -> String {
        if let Some(shown) = &view.shown {
            return self.describe_shown(shown);
        }
        let game = &self.current.game;
        let two = self.current.players == 2;
        if view.over {
            let title = self.title(view);
            let end = if title.ends_with('!') { "" } else { "." };
            return format!("{title}{end} {} to {}.", self.score_of(&game.board, Player::Green), self.score_of(&game.board, Player::Purple));
        }
        let mut parts: Vec<String> = Vec::new();
        let last_move = self.current.last_move;
        if let Some(played) = last_move {
            let who = self.name_of(played.player);
            if played.captured > 0 {
                parts.push(format!("{who} captured {}.", stone_count(played.captured)));
            }
            if played.again && played.player == game.turn {
                parts.push(if two {
                    format!("The last stone landed in {who}’s store: {who} goes again.")
                } else if played.player == Player::Green {
                    "Your last stone landed in your store: go again.".into()
                } else {
                    "Its last stone landed in its store: the computer goes again.".into()
                });
            }
        }
        let again = last_move.is_some_and(|played| played.again);
        if view.is_computers_turn {
            if self.stuck_on == Some(*game) {
                parts.push(if state::playable_pits(&self.rules, &game.board, Player::Purple).is_empty() {
                    "The computer has no pit it can sow.".into()
                } else {
                    "The computer can’t decide which pit to sow.".into()
                });
            } else if !again {
                parts.push("The computer is thinking…".into());
            }
            return parts.join(" ");
        }
        let turn_name = self.name_of(game.turn);
        if state::playable_pits(&self.rules, &game.board, game.turn).is_empty() {
            parts.push(if two { format!("{turn_name} has no pit they can sow.") } else { "You have no pit you can sow.".into() });
        } else if last_move.is_none() {
            parts.push(if two { "Green begins: pick a pit on the bottom row.".into() } else { "You begin: pick a pit on your side, the bottom row.".into() });
        } else if !again {
            parts.push(if two { format!("{turn_name}’s turn.") } else { "Your turn.".into() });
        }
        parts.join(" ")
    }

    /// The pit the keyboard is on, for the line under the board.
    fn focused(&self, view: &View) -> String {
        let (Some(active), Some((_, Source::Keyboard))) = (view.active, self.cursor) else { return String::new() };
        let stones = state::stones_in(&view.board, active);
        let mut text = format!("Pit {}: ", pit_number(active));
        if stones == 0 {
            return text + "empty. ";
        }
        text += &stone_count(stones);
        if let Some(preview) = &view.preview {
            if preview.again {
                text += ", ending in your store: another turn";
            }
            if preview.target.is_some() {
                text += &format!(", ending in an empty pit: you take {}", preview.taken);
            }
        }
        text + ". "
    }

    /// The line under the board.
    pub fn readout(&self) -> String {
        let view = self.view();
        self.focused(&view) + &self.describe_turn(&view)
    }

    // Input

    fn try_sow(&mut self, view: &View, pit: usize) {
        if view.playable.contains(&pit) {
            self.sow(pit);
        }
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let view = self.view();
        let (order, playable, active) = (&view.order, &view.playable, view.active);
        let at = active.and_then(|active| order.iter().position(|&pit| pit == active));
        let first = playable.first().or(order.first()).copied();
        let mut pit = None;
        if pressed(Key::ArrowLeft) {
            pit = at.map_or(first, |at| order.get(at.saturating_sub(1)).copied());
        }
        if pressed(Key::ArrowRight) {
            pit = at.map_or(first, |at| order.get((at + 1).min(order.len() - 1)).copied());
        }
        if pressed(Key::Home) {
            pit = order.first().copied();
        }
        if pressed(Key::End) {
            pit = order.last().copied();
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            if Self::result_shows(&view) {
                self.act(Action::NewGame);
                return;
            }
            if let Some(active) = active {
                self.try_sow(&view, active);
            }
            pit = active.or(first);
        }
        if pressed(Key::N) {
            self.act(Action::NewGame);
            return;
        }
        if let Some(pit) = pit {
            self.cursor = Some((pit, Source::Keyboard));
        }
    }

    // Time

    /// Moves the pictures and animations on, and lets the computer play.
    /// Returns whether anything is still changing.
    fn animate(&mut self, seconds: f32) -> bool {
        self.clock += seconds;
        if state::is_showing(&self.current) {
            self.frame_time += seconds;
            let stones = self.current.last_move.map_or(1, |played| played.stones);
            let duration = state::frame_duration(&self.current.frames[self.current.frame], stones);
            if self.frame_time >= duration {
                self.frame_time = (self.frame_time - duration).min(duration);
                self.current = state::tick(&self.current);
            }
        } else {
            self.frame_time = 0.0;
        }
        let view = self.view();

        let mut fading = false;
        for player in PLAYERS {
            let target = if view.mover == Some(player) { 1.0 } else { 0.0 };
            let index = player as usize;
            let (tray, turn) = (self.tray_fade[index], self.turn_fade[index]);
            self.tray_fade[index] = approach(tray, target, seconds / 0.2);
            self.turn_fade[index] = approach(turn, target, seconds / 0.16);
            fading |= self.tray_fade[index] != tray || self.turn_fade[index] != turn;
        }

        // Stones that just dropped in grow into place.
        for index in 0..14 {
            let count = (state::stones_in(&view.board, index) as usize).min(96);
            let ages = &mut self.stone_ages[index];
            ages.extend((self.seen_counts[index]..count).map(|stone| (stone, 0.0)));
            for (_, age) in ages.iter_mut() {
                *age += seconds;
            }
            ages.retain(|&(stone, age)| stone < count && age < 0.24);
            self.seen_counts[index] = count;
        }
        let growing = self.stone_ages.iter().any(|ages| !ages.is_empty());

        // Pits that a capture or a sweep empties flash.
        if let Some(shown) = &view.shown
            && matches!(shown.kind, FrameKind::Capture | FrameKind::Sweep)
            && self.taken_key != Some((self.moves, self.current.frame))
        {
            self.taken_key = Some((self.moves, self.current.frame));
            self.taken_age = 0.0;
        }
        self.taken_age += seconds;

        // The hand glides from pit to pit.
        match Self::hand_index(&view) {
            None => self.hand_to = None,
            Some(hand) => {
                let target = layout::hand_of(hand);
                match self.hand_to {
                    None => {
                        self.hand_from = target;
                        self.hand_to = Some(target);
                        self.hand_age = 1.0;
                    }
                    Some(to) if to != target => {
                        self.hand_from = self.hand_position().unwrap_or(target);
                        self.hand_to = Some(target);
                        self.hand_age = 0.0;
                    }
                    Some(_) => {}
                }
                self.hand_age += seconds;
            }
        }

        let pulsing = view.preview.as_ref().is_some_and(|preview| preview.target.is_some() || preview.again);
        let thinking = self.think(seconds, &view);
        fading || growing || thinking || pulsing || view.shown.is_some() || self.taken_age < 0.8
    }

    /// The computer works out its pit at once, so that an error in a step
    /// shows straight away, and sows it a moment later. Returns whether it's
    /// still thinking.
    fn think(&mut self, seconds: f32, view: &View) -> bool {
        let game = self.current.game;
        if !view.is_computers_turn {
            self.plan_for = None;
            return false;
        }
        if self.plan_for != Some(game) {
            self.plan_for = Some(game);
            self.plan = state::computer_move(&self.rules, &game.board, Player::Purple, self.current.level, self.random.next_f64());
            self.thinking = 0.0;
        }
        self.thinking += seconds;
        if self.stuck_on == Some(game) {
            return false;
        }
        if self.thinking < COMPUTER_DELAY {
            return true;
        }
        match self.plan {
            Some(pit) if state::can_sow(&self.rules, &game, pit) => self.sow(pit),
            _ => self.stuck_on = Some(game),
        }
        true
    }

    fn hand_index(view: &View) -> Option<usize> {
        let shown = view.shown.as_ref()?;
        (matches!(shown.kind, FrameKind::Pick | FrameKind::Drop) && state::is_spot(shown.hand)).then_some(shown.hand)
    }

    fn hand_position(&self) -> Option<Pos2> {
        let to = self.hand_to?;
        Some(self.hand_from.lerp(to, theme::ease_out(self.hand_age / 0.15)))
    }

    // Drawing

    fn draw_board(&self, painter: &Painter, view: &View) {
        let scale = self.scale;
        let (tray, tray_turn) = tray_colors();
        for player in PLAYERS {
            let fade = self.tray_fade[player as usize];
            let top = if player == Player::Purple { layout::TRAY_TOP } else { layout::TRAY_BOTTOM - layout::TRAY_HEIGHT };
            let rect = Rect::from_min_size(self.to_screen(pos2(layout::TRAY_LEFT, top)), vec2(layout::TRAY_WIDTH, layout::TRAY_HEIGHT) * scale);
            let edge = theme::mix(theme::BOARD, color(player), 0.3 + 0.7 * fade);
            painter.rect(rect, rect.height() / 2.0, theme::mix(tray, tray_turn, fade), Stroke::new(2.5 * scale, edge), StrokeKind::Middle);
        }

        let owners = [6, 13].map(|index| (index, state::store_owner(&self.rules, index)));
        let owner_of = |index: usize| owners.iter().find(|(store, _)| *store == index).and_then(|(_, owner)| *owner);
        let show_last = view.shown.is_none() && view.preview.is_none() && self.current.last_move.is_some();
        for index in 0..14 {
            self.draw_spot(painter, view, index, owner_of(index), show_last);
        }

        if let (Some(preview), Some(turn)) = (&view.preview, view.human_turn) {
            let alpha = 0.14 + 0.28 * pulse(self.clock);
            let targets = [preview.target, if preview.again { preview.last } else { None }];
            for index in targets.into_iter().flatten().filter(|&index| state::is_spot(index)) {
                let ring = self.ring(index);
                ring.fill(painter, color(turn).gamma_multiply(alpha));
                ring.dashed(painter, Stroke::new(4.0 * scale, color(turn)), 9.0 * scale, 7.0 * scale);
            }
            let mut seen = Vec::new();
            for &index in &preview.path {
                if seen.contains(&index) {
                    continue;
                }
                seen.push(index);
                if Some(index) == preview.last {
                    self.ring(index).stroke(painter, Stroke::new(5.0 * scale, color(turn)));
                } else {
                    self.ring(index).dashed(painter, Stroke::new(3.0 * scale, white(0.55)), 6.0 * scale, 7.0 * scale);
                }
            }
        }
        if let Some(active) = view.active {
            self.ring(active).stroke(painter, Stroke::new(10.0 * scale, white(0.3)));
        }
        if show_last
            && let Some(played) = self.current.last_move
            && state::is_spot(played.last)
            && !layout::is_store(played.last)
        {
            self.ring(played.last).dashed(painter, Stroke::new(2.5 * scale, white(0.4)), 3.0 * scale, 6.0 * scale);
        }

        // The numbers, and how often a big pit's stones pass a pit.
        for index in 0..14 {
            let at = self.to_screen(layout::label_of(index));
            let text = view.board[index].to_string();
            if let Some(owner) = owner_of(index) {
                draw_symbol(painter, owner, color(owner), at - vec2(18.0 * scale, 0.0), 22.0 * scale);
                painter.text(at + vec2(12.0 * scale, 0.0), Align2::CENTER_CENTER, text, ui::bold(28.0 * scale), PALE);
            } else {
                painter.text(at, Align2::CENTER_CENTER, text, ui::bold(24.0 * scale), theme::mix(theme::BOARD, PALE, 0.8));
            }
        }
        if let Some(preview) = &view.preview {
            for index in 0..14 {
                let laps = preview.path.iter().filter(|&&each| each == index).count();
                if laps >= 2 {
                    let at = self.to_screen(layout::hand_of(index)) + vec2(30.0 * scale, 0.0);
                    painter.text(at, Align2::LEFT_CENTER, format!("×{laps}"), ui::bold(20.0 * scale), PALE);
                }
            }
        }

        // The stones still to sow, going from pit to pit.
        if let (Some(shown), Some(played), Some(hand)) = (&view.shown, self.current.last_move, self.hand_position())
            && Self::hand_index(view).is_some()
        {
            let center = self.to_screen(hand);
            let radius = if shown.holding > 0 { 19.0 } else { 9.0 } * scale;
            painter.circle(center, radius, color(played.player), Stroke::new(2.0 * scale, black(0.35)));
            if shown.holding > 0 {
                painter.text(center, Align2::CENTER_CENTER, shown.holding.to_string(), ui::bold(22.0 * scale), theme::BOARD);
            }
        }
    }

    fn ring(&self, index: usize) -> Ring {
        let center = self.to_screen(layout::center_of(index));
        if layout::is_store(index) {
            let size = vec2(layout::STORE_WIDTH + 12.0, layout::TRAY_BOTTOM - layout::TRAY_TOP + 12.0) * self.scale;
            Ring::Stadium(Rect::from_center_size(center, size))
        } else {
            Ring::Circle(center, (layout::PIT_RADIUS + 7.0) * self.scale)
        }
    }

    /// A pit or store, and the stones in it.
    fn draw_spot(&self, painter: &Painter, view: &View, index: usize, owner: Option<Player>, show_last: bool) {
        let scale = self.scale;
        let (tray, tray_turn) = tray_colors();
        let store = layout::is_store(index);
        let center = self.to_screen(layout::center_of(index));
        let row_owner = if index < 6 { Player::Green } else { Player::Purple };
        let background = if store { theme::BOARD } else { theme::mix(tray, tray_turn, self.tray_fade[row_owner as usize]) };
        let mut fill = theme::mix(background, Color32::BLACK, 0.34);
        if let Some(shown) = &view.shown {
            if shown.kind == FrameKind::Drop && shown.hand == index {
                fill = theme::mix(background, theme::WHITE, 0.14);
            }
            if shown.taken.contains(&index) {
                fill = theme::mix(theme::mix(background, theme::WHITE, 0.4), fill, theme::ease_out(self.taken_age / 0.7));
            }
        }
        let mut edge = if store { white(0.14) } else if view.playable.contains(&index) { white(0.28) } else { white(0.07) };
        let mut width = if store { 3.0 } else { 2.0 };
        if let Some(owner) = owner {
            edge = color(owner);
        }
        let from = show_last && self.current.last_move.is_some_and(|played| played.pit == index);
        if let (true, Some(played)) = (from, self.current.last_move) {
            edge = color(played.player);
            width = 3.0;
        }
        let ring = if store {
            let size = vec2(layout::STORE_WIDTH, layout::TRAY_BOTTOM - layout::TRAY_TOP) * scale;
            Ring::Stadium(Rect::from_center_size(center, size))
        } else {
            Ring::Circle(center, layout::PIT_RADIUS * scale)
        };
        ring.fill(painter, fill);
        if from {
            ring.dashed(painter, Stroke::new(width * scale, edge), 7.0 * scale, 6.0 * scale);
        } else {
            ring.stroke(painter, Stroke::new(width * scale, edge));
        }

        let shades = shades();
        let count = (state::stones_in(&view.board, index) as usize).min(96);
        for (number, stone) in layout::stones_of(count, index).into_iter().enumerate() {
            let at = center + stone.offset * scale;
            let age = self.stone_ages[index].iter().find(|(each, _)| *each == number).map(|&(_, age)| age);
            let grow = age.map_or(1.0, |age| theme::ease_out(age / 0.24));
            let r = stone.r * scale * (1.8 - 0.8 * grow);
            painter.circle(at, r, shades[stone.shade].gamma_multiply(grow), Stroke::new(1.2 * scale, black(0.38 * grow)));
            painter.circle_filled(at + vec2(-0.32, -0.36) * r, r * 0.34, white(0.55 * grow));
        }
    }

    fn draw_controls(&self, ui: &mut Ui, column: Rect, top: f32) -> Option<Action> {
        let mut action = None;
        let (players, level) = (self.current.players, self.current.level);
        let row = Rect::from_min_size(pos2(column.left(), top), vec2(column.width(), 40.0));
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            if let Some(index) = ui::choice_row(ui, "Players", &["1", "2"], Some(usize::from(players) - 1), true) {
                action = Some(Action::Players(index as u8 + 1));
            }
            ui.add_space(12.0);
            let selected = LEVELS.iter().position(|&each| each == level);
            if let Some(index) = ui::choice_row(ui, "Level", &LEVELS.map(level_name), selected, players == 1) {
                action = Some(Action::Level(LEVELS[index]));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::button(ui, "New game", ui::Look::Plain, true).clicked() {
                    action = Some(Action::NewGame);
                }
            });
        });
        action
    }
}

/// The panel over the board when the game ends, with the score between the
/// badges of the players. Returns true when its button is clicked.
fn result_panel(ui: &mut Ui, over: Rect, title: &str, green: u32, purple: u32) -> bool {
    let score = format!("{green} – {purple}");
    let score_width = ui::text_width(ui, &score, ui::bold(34.0));
    let lines = ["The bigger store wins.".to_owned()];
    let drawing = Some(vec2(score_width + 2.0 * (28.0 + 10.0), 34.0));
    let shown = ui::result_panel_with(ui, over, &ui::Panel { title, lines: &lines, drawing, buttons: &["Play again"], ..ui::Panel::default() });
    let painter = ui.painter();
    let score_rect = painter.text(shown.drawing.center(), Align2::CENTER_CENTER, &score, ui::bold(34.0), theme::TEXT);
    for (player, x) in [(Player::Green, score_rect.left() - 10.0 - 14.0), (Player::Purple, score_rect.right() + 10.0 + 14.0)] {
        draw_badge(painter, player, Rect::from_center_size(pos2(x, score_rect.center().y), vec2(28.0, 28.0)));
    }
    shown.clicked.is_some()
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);

        // Sizes: the board gets whatever room the header, the readout and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let room = area.height() - (66.0 + 14.0 + 20.0) - (12.0 + READOUT_HEIGHT + 8.0 + 40.0);
        self.scale = ((area.width() - 20.0).min(MOST_WIDTH) / layout::WIDTH).min(room / layout::HEIGHT).max(0.4);
        let size = vec2((layout::WIDTH * self.scale).round(), (layout::HEIGHT * self.scale).round());
        let column = Rect::from_min_size(pos2((area.center().x - size.x / 2.0 - 10.0).round(), area.top()), vec2(size.x + 20.0, area.height()));

        // The mouse.
        let board = Rect::from_min_size(pos2(column.left() + 10.0, area.top() + 66.0 + 14.0 + 10.0), size);
        self.board_rect = board;
        let response = ui.interact(board.expand(10.0), ui.id().with("board"), Sense::click());
        let pointer = response.hover_pos();
        let hovered = pointer.and_then(|pos| self.pit_at(pos));
        let moved = pointer.is_some() && pointer != self.last_pointer;
        self.last_pointer = pointer;
        let from_mouse = matches!(self.cursor, Some((_, Source::Mouse)));
        if response.hovered() && (moved || from_mouse) {
            match hovered {
                Some(pit) => self.cursor = Some((pit, Source::Mouse)),
                None if from_mouse => self.cursor = None,
                None => {}
            }
        } else if !response.hovered() && from_mouse {
            self.cursor = None;
        }
        if ui.input(|input| input.pointer.any_pressed()) && !response.hovered() && matches!(self.cursor, Some((_, Source::Keyboard))) {
            self.cursor = None;
        }
        if response.clicked()
            && let Some(pit) = response.interact_pointer_pos().and_then(|pos| self.pit_at(pos))
        {
            let view = self.view();
            self.try_sow(&view, pit);
        }

        let busy = self.animate(seconds);
        let view = self.view();
        if response.hovered() {
            if hovered.is_some_and(|pit| view.playable.contains(&pit)) {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if view.is_computers_turn {
                ui.ctx().set_cursor_icon(CursorIcon::Progress);
            }
        }

        let badges = PLAYERS.map(|player| move |painter: &Painter, rect: Rect| draw_badge(painter, player, rect));
        let stats: Vec<ui::Stat> = PLAYERS
            .into_iter()
            .enumerate()
            .map(|(index, player)| {
                let label = match (self.current.players, player) {
                    (2, _) => player_name(player),
                    (_, Player::Green) => "You",
                    (_, Player::Purple) => "Computer",
                };
                ui::Stat::new(label, self.score_of(&view.board, player).to_string()).icon(16.0, &badges[index]).active(self.turn_fade[index])
            })
            .collect();
        ui::header_stats(ui, column, "Mancala", &stats);
        let painter = ui.painter().clone();
        ui::board_frame(&painter, board);
        if view.active.is_some() && matches!(self.cursor, Some((_, Source::Keyboard))) {
            ui::outline(&painter, board.expand(16.0), 19.0, 3.0, theme::ACCENT);
        }
        self.draw_board(&painter, &view);

        // The line under the board, and the choices.
        let text = self.focused(&view) + &self.describe_turn(&view);
        let top = board.bottom() + 22.0;
        ui::wrapped(&painter, pos2(column.left(), top), &text, ui::regular(16.0), theme::MUTED, column.width());
        let mut action = self.draw_controls(ui, column, top + READOUT_HEIGHT + 8.0);

        // The end of the game.
        if Self::result_shows(&view) {
            let game = &self.current.game;
            let (green, purple) = (self.score_of(&game.board, Player::Green), self.score_of(&game.board, Player::Purple));
            if result_panel(ui, board, &self.title(&view), green, purple) {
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
