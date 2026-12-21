//! Reversi on the screen: the board, the disc counts, the choices and the computer.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use kit::egui::{
    self, Align, Align2, Color32, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Stroke, Ui,
    UiBuilder, Vec2, pos2, vec2,
};
use kit::{Random, theme, ui};

use crate::model::{Cell, DIRECTIONS, Direction, DiscCounts, GameState, LEVELS, Level, PLAYERS, Player, SIZE};
use crate::{Rules, saved, state};

/// How long the computer seems to think, in seconds.
const COMPUTER_DELAY: f32 = 0.7;
/// How long the last flips show before the result covers the middle.
const RESULT_DELAY: f32 = 0.9;
/// How much later each disc in a line flips than the one before it, in seconds.
const FLIP_STAGGER: f32 = 0.07;
/// How long each half of a flip takes: the old disc narrowing, the new one widening.
const FLIP_TIME: f32 = 0.13;
const PLACE_TIME: f32 = 0.22;
/// Where the keyboard cursor starts when there's no move to start on.
const MIDDLE: Cell = Cell { col: SIZE as i32 / 2 - 1, row: SIZE as i32 / 2 - 1 };
const SQUARE: Color32 = theme::BOARD_LINE;
/// The square of the latest disc stays a little lighter.
const SQUARE_LAST: Color32 = Color32::from_rgb(47, 71, 91);
const GAP: f32 = 4.0;
const ARROWS: [(Key, Direction); 4] = [
    (Key::ArrowLeft, DIRECTIONS[6]),
    (Key::ArrowRight, DIRECTIONS[2]),
    (Key::ArrowUp, DIRECTIONS[0]),
    (Key::ArrowDown, DIRECTIONS[4]),
];

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Medium => "Medium",
        Level::Hard => "Hard",
    }
}

fn color_word(player: Player) -> &'static str {
    match player {
        Player::Yellow => "yellow",
        Player::Purple => "purple",
    }
}

/// The CSS timing function cubic-bezier(x1, y1, x2, y2) at t, from 0 to 1.
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    let curve = |a: f32, b: f32, s: f32| 3.0 * (1.0 - s) * (1.0 - s) * s * a + 3.0 * (1.0 - s) * s * s * b + s * s * s;
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let middle = (low + high) / 2.0;
        if curve(x1, x2, middle) < t {
            low = middle;
        } else {
            high = middle;
        }
    }
    curve(y1, y2, (low + high) / 2.0)
}

/// A new disc grows a little too big, then settles.
fn place_ease(t: f32) -> f32 {
    cubic_bezier(0.3, 0.0, 0.3, 1.4, t)
}

/// value moved toward target by at most step.
fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target { (value + step).min(target) } else { (value - step).max(target) }
}

/// How many steps apart two cells are, diagonals included.
fn distance(a: Cell, b: Cell) -> i32 {
    (a.col - b.col).abs().max((a.row - b.row).abs())
}

/// Which disc to draw: one on the board, or the small one on a disc that a move would flip.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
    Disc,
    Mark,
}

/// How to draw a disc: alpha says how opaque it is, and scale_x how wide
/// while it flips. A purple ring that is squeezed shows hole, the color
/// under it, in the middle.
#[derive(Clone, Copy)]
struct Style {
    kind: Kind,
    alpha: f32,
    scale_x: f32,
    hole: Color32,
}

impl Style {
    const SOLID: Style = Style { kind: Kind::Disc, alpha: 1.0, scale_x: 1.0, hole: theme::BOARD };
}

/// Draws player's disc in a square of size pixels around center, laid out as
/// the web version's 24 x 24 picture: yellow is a round disc and purple a
/// ring, so they differ in shape, not only in color.
fn draw_disc(painter: &Painter, player: Player, center: Pos2, size: f32, style: Style) {
    let Style { kind, alpha, scale_x, hole } = style;
    if size < 1.0 || alpha <= 0.0 || scale_x <= 0.0 {
        return;
    }
    let unit = size / 24.0;
    let fade = |color: Color32| if alpha >= 1.0 { color } else { color.gamma_multiply(alpha) };
    let squeeze = |radius: f32| vec2(radius * scale_x, radius);
    match (player, kind) {
        (Player::Yellow, Kind::Disc) => {
            if scale_x >= 1.0 {
                painter.circle_filled(center, 9.625 * unit, fade(theme::YELLOW));
                painter.circle_stroke(center, 10.0 * unit, Stroke::new(0.75 * unit, fade(theme::YELLOW_INK)));
            } else {
                painter.add(egui::Shape::ellipse_filled(center, squeeze(10.375 * unit), fade(theme::YELLOW_INK)));
                painter.add(egui::Shape::ellipse_filled(center, squeeze(9.625 * unit), fade(theme::YELLOW)));
            }
        }
        (Player::Yellow, Kind::Mark) => {
            // A dark rim around it, so it stands out on a disc of the same color.
            painter.circle_filled(center, 10.0 * unit, fade(theme::YELLOW));
            painter.circle_stroke(center, 10.625 * unit, Stroke::new(1.25 * unit, fade(theme::BOARD)));
        }
        (Player::Purple, _) => {
            let width = if kind == Kind::Mark { 6.0 } else { 5.0 } * unit;
            if scale_x >= 1.0 {
                painter.circle_stroke(center, 7.5 * unit, Stroke::new(width, fade(theme::PURPLE)));
            } else {
                painter.add(egui::Shape::ellipse_filled(center, squeeze(7.5 * unit + width / 2.0), fade(theme::PURPLE)));
                painter.add(egui::Shape::ellipse_filled(center, squeeze(7.5 * unit - width / 2.0), hole));
            }
        }
    }
}

/// player's disc, disc pixels wide, on a dark square with rounded corners:
/// the one beside each name, and on the result panel.
fn draw_badge(painter: &Painter, player: Player, rect: Rect, radius: f32, disc: f32) {
    painter.rect_filled(rect, radius, theme::BOARD);
    draw_disc(painter, player, rect.center(), disc, Style::SOLID);
}

/// The panel over the board when the game ends, with the score between a disc
/// of each player. Returns true when its button is clicked.
fn result_panel(ui: &mut Ui, over: Rect, title: &str, how: &str, counts: DiscCounts) -> bool {
    let score = format!("{} – {}", counts.yellow, counts.purple);
    let score_width = ui::text_width(ui, &score, ui::bold(34.0));
    let lines = [how.to_owned()];
    let drawing = Some(vec2(score_width + 2.0 * (32.0 + 12.0), 32.0));
    let shown = ui::result_panel_with(ui, over, &ui::Panel { title, lines: &lines, drawing, buttons: &["Play again"], ..ui::Panel::default() });
    let painter = ui.painter();
    let score_rect = painter.text(shown.drawing.center(), Align2::CENTER_CENTER, &score, ui::bold(34.0), theme::TEXT);
    for (player, x) in [(Player::Yellow, score_rect.left() - 12.0 - 16.0), (Player::Purple, score_rect.right() + 12.0 + 16.0)] {
        draw_badge(painter, player, Rect::from_center_size(pos2(x, score_rect.center().y), vec2(32.0, 32.0)), 8.0, 26.0);
    }
    shown.clicked.is_some()
}

fn count(amount: usize, noun: &str) -> String {
    format!("{amount} {noun}{}", if amount == 1 { "" } else { "s" })
}

fn is_in(cells: &[Cell], cell: Cell) -> bool {
    cells.contains(&cell)
}

/// What the rules say about the board now.
struct View {
    pieces: [[Option<Player>; SIZE]; SIZE],
    counts: DiscCounts,
    is_over: bool,
    is_computers_turn: bool,
    /// Whose disc a click places now, or None while clicks do nothing.
    human_turn: Option<Player>,
    /// Where human_turn may play, on the board.
    moves: Vec<Cell>,
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The square picked with the keyboard, or None while the mouse is used.
    cursor: Option<Cell>,
    hovered: Option<Cell>,
    /// The state the computer is thinking about, the cell it picked, and for how long.
    plan_for: Option<GameState>,
    plan: Option<Cell>,
    thinking: f32,
    /// The state in which the computer found no move to play, if any.
    stuck_on: Option<GameState>,
    // Animations: how long ago the latest move was made, and the fades.
    seen_move: Option<crate::model::Move>,
    move_age: f32,
    last_fade: [[f32; SIZE]; SIZE],
    ghost_fade: [[f32; SIZE]; SIZE],
    mark_ages: [[Option<f32>; SIZE]; SIZE],
    turn_fade: [f32; 2],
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
            state: state::start_game(players, level),
            cursor: None,
            hovered: None,
            plan_for: None,
            plan: None,
            thinking: 0.0,
            stuck_on: None,
            seen_move: None,
            move_age: 1.0,
            last_fade: [[0.0; SIZE]; SIZE],
            ghost_fade: [[0.0; SIZE]; SIZE],
            mark_ages: [[None; SIZE]; SIZE],
            turn_fade: [1.0, 0.0],
            over_for: 0.0,
            board_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Starts from state instead, as tests do.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// The square picked with the keyboard, if any.
    pub fn cursor(&self) -> Option<Cell> {
        self.cursor
    }

    /// The text under the board: what the cursor is on, and whose turn it is.
    pub fn readout(&self) -> String {
        let view = self.view();
        self.describe_cursor(&view, &self.preview(&view)) + &self.describe_turn(&view)
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// Where the square at cell was drawn last time.
    pub fn square_rect(&self, cell: Cell) -> Rect {
        let size = (self.board_rect.width() - (SIZE as f32 - 1.0) * GAP) / SIZE as f32;
        let min = self.board_rect.min + vec2(cell.col as f32, cell.row as f32) * (size + GAP);
        Rect::from_min_size(min, vec2(size, size))
    }

    fn square_at(&self, pos: Pos2) -> Option<Cell> {
        (0..SIZE as i32).flat_map(|row| (0..SIZE as i32).map(move |col| Cell { col, row })).find(|&cell| self.square_rect(cell).contains(pos))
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

    pub fn place(&mut self, cell: Cell) {
        self.state = state::place(&self.rules, &self.state, cell);
    }

    fn try_place(&mut self, cell: Cell) {
        if self.view().human_turn.is_some() {
            self.place(cell);
        }
    }

    // What the board says

    fn view(&self) -> View {
        let rules = &self.rules;
        let board = &self.state.board;
        let pieces = std::array::from_fn(|row| std::array::from_fn(|col| (rules.piece_at)(board, Cell { col: col as i32, row: row as i32 })));
        let is_over = self.state.turn.is_none();
        let is_computers_turn = self.state.players == 1 && self.state.turn == Some(Player::Purple);
        let human_turn = if is_over || is_computers_turn { None } else { self.state.turn };
        let moves = match human_turn {
            Some(turn) => (rules.legal_moves)(board, turn).into_iter().filter(|&cell| state::is_on_board(cell)).collect(),
            None => Vec::new(),
        };
        View { pieces, counts: (rules.count_discs)(board), is_over, is_computers_turn, human_turn, moves }
    }

    /// The square under the keyboard cursor, or else under the mouse.
    fn target(&self) -> Option<Cell> {
        self.cursor.or(self.hovered)
    }

    /// The discs that a move on the target would flip.
    fn preview(&self, view: &View) -> Vec<Cell> {
        match (view.human_turn, self.target()) {
            (Some(turn), Some(target)) if is_in(&view.moves, target) => state::flips(&self.rules, &self.state.board, target, turn),
            _ => Vec::new(),
        }
    }

    fn winner(counts: DiscCounts) -> Option<Player> {
        match counts.yellow.cmp(&counts.purple) {
            std::cmp::Ordering::Greater => Some(Player::Yellow),
            std::cmp::Ordering::Less => Some(Player::Purple),
            std::cmp::Ordering::Equal => None,
        }
    }

    fn result_shows(&self, view: &View) -> bool {
        view.is_over && self.over_for > RESULT_DELAY
    }

    /// "You" and "The computer" with 1 player, the colors with 2.
    fn name_of(&self, player: Player) -> String {
        match (self.state.players, player) {
            (2, _) => format!("{player:?}"),
            (_, Player::Yellow) => "You".into(),
            (_, Player::Purple) => "The computer".into(),
        }
    }

    fn title(&self, counts: DiscCounts) -> String {
        match (Self::winner(counts), self.state.players) {
            (None, _) => "It’s a draw".into(),
            (Some(won), 2) => format!("{won:?} wins!"),
            (Some(Player::Yellow), _) => "You win!".into(),
            (Some(Player::Purple), _) => "The computer wins".into(),
        }
    }

    fn how(counts: DiscCounts) -> &'static str {
        if counts.yellow + counts.purple == SIZE * SIZE { "The board is full." } else { "Neither player can move." }
    }

    fn describe_turn(&self, view: &View) -> String {
        let counts = view.counts;
        let one = self.state.players == 1;
        if view.is_over {
            let title = self.title(counts);
            let stop = if title.ends_with('!') { "" } else { "." };
            return format!("{title}{stop} {} to {}. {}", counts.yellow, counts.purple, Self::how(counts));
        }
        let mut parts = Vec::new();
        let last = &self.state.last_move;
        if let Some(last) = last {
            parts.push(format!("{} flipped {}.", self.name_of(last.player), count(last.flipped.len(), "disc")));
        }
        let passed = self.state.passed;
        if let Some(passed) = passed {
            if one && passed == Player::Yellow {
                parts.push("You have no move and pass.".into());
            } else {
                parts.push(format!("{} has no move and passes.", self.name_of(passed)));
            }
        }
        if view.is_computers_turn {
            if self.stuck_on.as_ref() != Some(&self.state) {
                parts.push("The computer is thinking…".into());
            } else if (self.rules.legal_moves)(&self.state.board, Player::Purple).is_empty() {
                parts.push("The computer has no move.".into());
            } else {
                parts.push("The computer can’t decide where to play.".into());
            }
        } else if view.moves.is_empty() {
            match self.state.turn {
                Some(turn) if !one => parts.push(format!("{} has no move.", self.name_of(turn))),
                _ => parts.push("You have no move.".into()),
            }
        } else if last.is_none() {
            parts.push(if one { "You play yellow and go first. The dots show where you can play." } else { "Yellow goes first. The dots show where you can play." }.into());
        } else {
            let again = if passed.is_some() { " again" } else { "" };
            match self.state.turn {
                Some(turn) if !one => parts.push(format!("{}’s turn{again}.", self.name_of(turn))),
                _ => parts.push(format!("Your turn{again}.")),
            }
        }
        parts.join(" ")
    }

    fn describe_cursor(&self, view: &View, preview: &[Cell]) -> String {
        let Some(cursor) = self.cursor else { return String::new() };
        let place = format!("Row {}, column {}", cursor.row + 1, cursor.col + 1);
        if let Some(piece) = view.pieces[cursor.row as usize][cursor.col as usize] {
            return format!("{place}: {} disc. ", color_word(piece));
        }
        if view.human_turn.is_none() {
            return format!("{place}: empty. ");
        }
        if !is_in(&view.moves, cursor) {
            return format!("{place}: no move. ");
        }
        format!("{place}: flips {}. ", count(preview.len(), "disc"))
    }

    // Input

    fn start_cursor(&self, view: &View) -> Cell {
        view.moves.first().copied().unwrap_or(MIDDLE)
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, direction) in ARROWS {
            if pressed(key) {
                self.cursor = Some(match self.cursor {
                    None => self.start_cursor(&self.view()),
                    Some(cursor) => Some((self.rules.next_cell)(cursor, direction)).filter(|&next| state::is_on_board(next)).unwrap_or(cursor),
                });
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            let view = self.view();
            match self.cursor {
                _ if self.result_shows(&view) => self.act(Action::NewGame),
                None => self.cursor = Some(self.start_cursor(&view)),
                Some(cursor) => self.try_place(cursor),
            }
        }
    }

    // Time

    /// Moves the animations on, and lets the computer play. Returns whether
    /// anything is still changing.
    fn animate(&mut self, seconds: f32, view: &View, preview: &[Cell]) -> bool {
        let last = self.state.last_move.clone();
        if last != self.seen_move {
            self.seen_move = last.clone();
            self.move_age = 0.0;
        } else {
            self.move_age += seconds;
        }

        let target = self.target();
        let mut fading = false;
        for row in 0..SIZE {
            for col in 0..SIZE {
                let cell = Cell { col: col as i32, row: row as i32 };
                let is_last = last.as_ref().is_some_and(|last| last.cell == cell && view.pieces[row][col] == Some(last.player));
                let before = (self.last_fade[row][col], self.ghost_fade[row][col]);
                self.last_fade[row][col] = approach(before.0, if is_last { 1.0 } else { 0.0 }, seconds / 0.16);
                self.ghost_fade[row][col] = if is_in(&view.moves, cell) { approach(before.1, if target == Some(cell) { 1.0 } else { 0.0 }, seconds / 0.14) } else { 0.0 };
                fading |= (self.last_fade[row][col], self.ghost_fade[row][col]) != before;
                self.mark_ages[row][col] = if is_in(preview, cell) { Some(self.mark_ages[row][col].map_or(0.0, |age| age + seconds)) } else { None };
            }
        }
        for (fade, player) in self.turn_fade.iter_mut().zip(PLAYERS) {
            let before = *fade;
            *fade = approach(before, if self.state.turn == Some(player) { 1.0 } else { 0.0 }, seconds / 0.16);
            fading |= *fade != before;
        }
        self.over_for = if view.is_over { self.over_for + seconds } else { 0.0 };

        let flipping = last.as_ref().is_some_and(|last| {
            let furthest = last.flipped.iter().map(|&flip| distance(last.cell, flip)).max().unwrap_or(1);
            self.move_age < PLACE_TIME.max((furthest - 1) as f32 * FLIP_STAGGER + 2.0 * FLIP_TIME)
        });
        let marking = self.mark_ages.iter().flatten().flatten().any(|&age| age < 0.14);
        let waiting = view.is_over && self.over_for <= RESULT_DELAY + 0.05;
        let thinking = self.think(seconds, view);
        fading || flipping || marking || waiting || thinking
    }

    /// The computer works out its move at once, so that an error in a step
    /// shows straight away, and plays it a moment later. Returns whether it's
    /// still thinking.
    fn think(&mut self, seconds: f32, view: &View) -> bool {
        if !view.is_computers_turn {
            self.plan_for = None;
            return false;
        }
        if self.plan_for.as_ref() != Some(&self.state) {
            self.plan_for = Some(self.state.clone());
            self.plan = state::computer_move(&self.rules, &self.state.board, Player::Purple, self.state.level, self.random.next_f64());
            self.thinking = 0.0;
        }
        self.thinking += seconds;
        if self.stuck_on.as_ref() == Some(&self.state) {
            return false;
        }
        if self.thinking < COMPUTER_DELAY {
            return true;
        }
        if let Some(cell) = self.plan {
            let before = self.state.clone();
            self.place(cell);
            if self.state != before {
                return true;
            }
        }
        self.stuck_on = Some(self.state.clone());
        false
    }

    // Drawing

    /// The disc counts on the right of the title, each with a disc beside its
    /// name, and a line under the one whose turn it is.
    fn draw_stats(&self, ui: &Ui, column: Rect, counts: DiscCounts) {
        let badges = PLAYERS.map(|player| move |painter: &Painter, rect: Rect| draw_badge(painter, player, rect, 6.0, 16.0));
        let stats: Vec<ui::Stat> = PLAYERS
            .into_iter()
            .enumerate()
            .map(|(index, player)| {
                let label = if self.state.players == 1 && player == Player::Purple { "Computer".to_owned() } else { self.name_of(player) };
                ui::Stat::new(label, counts.of(player).to_string()).icon(20.0, &badges[index]).min_width(88.0).active(self.turn_fade[index])
            })
            .collect();
        ui::header_numbers(ui, column, &stats);
    }

    fn draw_squares(&self, painter: &Painter, view: &View, preview: &[Cell]) {
        let turn = view.human_turn;
        for row in 0..SIZE {
            for col in 0..SIZE {
                let cell = Cell { col: col as i32, row: row as i32 };
                let rect = self.square_rect(cell);
                let piece = view.pieces[row][col];
                let radius = rect.width() * 0.12;
                let background = theme::mix(SQUARE, SQUARE_LAST, self.last_fade[row][col]);
                painter.rect_filled(rect, radius, background);
                let size = rect.width() * 0.84;
                if let Some(piece) = piece {
                    self.draw_piece(painter, piece, cell, rect.center(), size, background);
                } else if let Some(turn) = turn
                    && is_in(&view.moves, cell)
                {
                    // Where you can play: a small disc of yours, which grows under the mouse or the cursor.
                    let grow = theme::ease_out(self.ghost_fade[row][col]);
                    draw_disc(painter, turn, rect.center(), rect.width() * (0.30 + 0.54 * grow), Style { alpha: 0.6 - 0.1 * grow, ..Style::SOLID });
                }
                if let (Some(_), Some(turn)) = (piece, turn)
                    && is_in(preview, cell)
                {
                    // On the discs that would flip: a small disc of the one who plays.
                    let shown = theme::ease_out(self.mark_ages[row][col].unwrap_or(1.0) / 0.14);
                    draw_disc(painter, turn, rect.center(), rect.width() * 0.34 * (0.5 + 0.5 * shown), Style { kind: Kind::Mark, alpha: shown, ..Style::SOLID });
                }
                if self.cursor == Some(cell) {
                    ui::outline(painter, rect.expand(2.0), radius + 2.0, 3.0, theme::WHITE);
                }
            }
        }
    }

    /// A disc, growing into place if it's new, or flipping if it just flipped:
    /// the old disc narrows to an edge, and the new one widens again. Discs
    /// further away from the new one flip a little later.
    fn draw_piece(&self, painter: &Painter, piece: Player, cell: Cell, center: Pos2, size: f32, background: Color32) {
        if let Some(last) = &self.state.last_move
            && piece == last.player
        {
            if cell == last.cell {
                let grow = place_ease(self.move_age / PLACE_TIME);
                draw_disc(painter, piece, center, size * (0.4 + 0.6 * grow), Style { alpha: grow.min(1.0), ..Style::SOLID });
                return;
            }
            if last.flipped.contains(&cell) {
                let age = self.move_age - (distance(last.cell, cell) - 1) as f32 * FLIP_STAGGER;
                if age < FLIP_TIME {
                    draw_disc(painter, state::other_player(piece), center, size, Style { scale_x: 1.0 - theme::ease_in(age / FLIP_TIME), hole: background, ..Style::SOLID });
                } else {
                    draw_disc(painter, piece, center, size, Style { scale_x: theme::ease_out((age - FLIP_TIME) / FLIP_TIME), hole: background, ..Style::SOLID });
                }
                return;
            }
        }
        draw_disc(painter, piece, center, size, Style::SOLID);
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);

        // Sizes: the board gets whatever room the header, two lines of readout and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let below = 10.0 + 22.0 + 44.0 + 8.0 + 40.0 + 12.0 + 40.0;
        let size = (area.bottom() - (area.top() + 66.0 + 14.0 + 10.0) - below).min(area.width() - 20.0).clamp(200.0, 520.0).floor();
        let column = Rect::from_min_size(pos2(area.center().x - size / 2.0 - 10.0, area.top()), vec2(size + 20.0, area.height()));

        let top = ui::header(ui, column, "Reversi", &[]) + 14.0;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 10.0), vec2(size, size));
        self.board_rect = board;

        // The mouse.
        let response = ui.interact(board.expand(10.0), ui.id().with("board"), Sense::click());
        self.hovered = response.hover_pos().and_then(|pos| self.square_at(pos));
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        if (moved && response.hovered()) || (ui.input(|input| input.pointer.any_pressed()) && !response.hovered()) {
            self.cursor = None;
        }
        if response.clicked()
            && let Some(cell) = response.interact_pointer_pos().and_then(|pos| self.square_at(pos))
        {
            self.try_place(cell);
        }

        let view = self.view();
        let preview = self.preview(&view);
        let busy = self.animate(seconds, &view, &preview);
        // The computer may have played: look again.
        let view = self.view();
        let preview = self.preview(&view);

        if let Some(cell) = self.hovered {
            if view.human_turn.is_some() && is_in(&view.moves, cell) {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if view.is_computers_turn {
                ui.ctx().set_cursor_icon(CursorIcon::Progress);
            }
        }

        self.draw_stats(ui, column, view.counts);
        ui::board_frame(ui.painter(), board);
        if self.cursor.is_some() {
            ui::outline(ui.painter(), board.expand(16.0), 19.0, 3.0, theme::ACCENT);
        }
        self.draw_squares(ui.painter(), &view, &preview);

        // The text under the board, and the choices.
        let text = ui::wrapped(ui.painter(), pos2(column.left(), board.bottom() + 22.0), &self.readout(), ui::regular(16.0), theme::MUTED, column.width());
        let mut action = None;
        let (players, level) = (self.state.players, self.state.level);
        let row = Rect::from_min_size(pos2(column.left(), (board.bottom() + 52.0).max(text.bottom() + 8.0)), vec2(column.width(), 40.0));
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
        if self.result_shows(&view) && result_panel(ui, board, &self.title(view.counts), Self::how(view.counts), view.counts) {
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
