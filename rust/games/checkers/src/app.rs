//! Checkers on the screen: the board, the piece counts, the choices and the
//! computer. Every rule comes from self.rules, so this runs on a learner's
//! functions too.

use kit::egui::epaint::CornerRadius;
use kit::egui::{Align, Color32, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use kit::{Random, theme, ui};

use crate::model::{Cell, DRAW_TURNS, Direction, GameState, LEVELS, Level, Move, PLAYERS, Piece, PieceCounts, Player, SIZE};
use crate::pieces::{self, Look, SQUARE_DARK, SQUARE_LIGHT};
use crate::{Rules, saved, state};

/// How long the computer seems to think, in seconds.
const COMPUTER_DELAY: f32 = 0.7;
/// How long the computer waits between the hops of a jump.
const HOP_DELAY: f32 = 0.45;
/// How long the last move shows before the result covers the middle.
const RESULT_DELAY: f32 = 0.8;
/// After how many quiet turns the text under the board counts down to a draw.
const DRAW_WARNING: u32 = DRAW_TURNS - 10;
/// How far a piece moves under the mouse before it counts as dragged.
const DRAG_START: f32 = 6.0;
/// Where the keyboard cursor starts when no piece can move.
const CORNER: Cell = Cell { col: 0, row: SIZE as i32 - 1 };
/// The dark squares the latest move went from and to stay a little lighter.
const SQUARE_LAST: Color32 = Color32::from_rgb(34, 57, 74);
/// How much of its square a piece fills.
const PIECE: f32 = 0.82;
// How long the animations take, in seconds.
const SLIDE_TIME: f32 = 0.24;
const HOP_TIME: f32 = 0.34;
const DROP_TIME: f32 = 0.16;
const GONE_DELAY: f32 = 0.15;
const GONE_TIME: f32 = 0.24;
const CROWN_DELAY: f32 = 0.26;
const CROWN_TIME: f32 = 0.32;
/// A target ring grows for this long, then shrinks for as long.
const PULSE_TIME: f32 = 0.9;
const ARROWS: [(Key, Direction); 4] = [
    (Key::ArrowLeft, Direction { col: -1, row: 0 }),
    (Key::ArrowRight, Direction { col: 1, row: 0 }),
    (Key::ArrowUp, Direction { col: 0, row: -1 }),
    (Key::ArrowDown, Direction { col: 0, row: 1 }),
];

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Medium => "Medium",
    }
}

fn color_word(player: Player) -> &'static str {
    match player {
        Player::Yellow => "yellow",
        Player::Blue => "blue",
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

/// Moves start and stop gently.
fn move_ease(t: f32) -> f32 {
    cubic_bezier(0.3, 0.0, 0.3, 1.0, t)
}

/// A new crown comes down a little too far, then settles.
fn crown_ease(t: f32) -> f32 {
    cubic_bezier(0.3, 0.0, 0.3, 1.5, t)
}

/// value moved toward target by at most step.
fn approach(value: f32, target: f32, step: f32) -> f32 {
    if value < target { (value + step).min(target) } else { (value - step).max(target) }
}

fn name(cell: Cell) -> String {
    format!("row {}, column {}", cell.row + 1, cell.col + 1)
}

fn piece_name(piece: Piece) -> String {
    format!("a {} {}", color_word(piece.player), if piece.is_king { "king" } else { "piece" })
}

/// The mouse button, down on the board.
#[derive(Clone, Copy)]
struct Press {
    cell: Cell,
    pos: Pos2,
    /// Whether it went down on a piece that may be dragged.
    on_piece: bool,
    dragging: bool,
}

/// A piece under the mouse: where it came from, how far it has gone, and the cell under the mouse.
#[derive(Clone, Copy)]
struct Drag {
    from: Cell,
    offset: Vec2,
    over: Option<Cell>,
}

/// What the rules say about the game now.
struct View {
    counts: PieceCounts,
    winner: Option<Player>,
    is_over: bool,
    is_computers_turn: bool,
    /// Whose pieces clicks move now, or None while clicks do nothing.
    human_turn: Option<Player>,
    /// The moves human_turn may make.
    moves: Vec<Move>,
    /// The picked piece, where it may go, and which ways it may move.
    active: Option<Cell>,
    targets: Vec<Move>,
    directions: Vec<Direction>,
}

impl View {
    fn is_movable(&self, cell: Cell) -> bool {
        self.moves.iter().any(|mv| mv.from == cell)
    }
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// Which squares are dark, as is_dark_square says, row by row.
    dark: [[bool; SIZE]; SIZE],
    /// The square picked with the keyboard, or None while the mouse is used.
    cursor: Option<Cell>,
    hovered: Option<Cell>,
    press: Option<Press>,
    drag: Option<Drag>,
    /// The last move made by dragging, which needs no slide to get there.
    dropped: Option<(Cell, Cell)>,
    /// A piece let go of where it can't go, sliding back: its cell, how far off it was, and for how long.
    returning: Option<(Cell, Vec2, f32)>,
    /// The state the computer is thinking about, the move it picked, and for how long.
    plan_for: Option<GameState>,
    plan: Option<Move>,
    thinking: f32,
    /// The state in which the computer found no move to make, if any.
    stuck_on: Option<GameState>,
    // Animations: how long ago the latest move was made, and the fades.
    seen_count: u32,
    move_age: f32,
    clock: f32,
    last_fade: [[f32; SIZE]; SIZE],
    lift: [[f32; SIZE]; SIZE],
    turn_fade: [f32; 2],
    arrows_for: Option<Cell>,
    arrows_age: f32,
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
        let dark = std::array::from_fn(|row| std::array::from_fn(|col| (rules.is_dark_square)(Cell { col: col as i32, row: row as i32 })));
        App {
            rules,
            random: Random::new(),
            state: state::start_game(&rules, players, level),
            dark,
            cursor: None,
            hovered: None,
            press: None,
            drag: None,
            dropped: None,
            returning: None,
            plan_for: None,
            plan: None,
            thinking: 0.0,
            stuck_on: None,
            seen_count: 0,
            move_age: 10.0,
            clock: 0.0,
            last_fade: [[0.0; SIZE]; SIZE],
            lift: [[0.0; SIZE]; SIZE],
            turn_fade: [1.0, 0.0],
            arrows_for: None,
            arrows_age: 1.0,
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

    /// Whether a piece is being dragged.
    pub fn is_dragging(&self) -> bool {
        self.drag.is_some()
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// Where the square at cell was drawn last time.
    pub fn square_rect(&self, cell: Cell) -> Rect {
        let board = self.board_rect;
        let edge = |start: f32, index: i32| (start + index as f32 * board.width() / SIZE as f32).round();
        Rect::from_min_max(pos2(edge(board.left(), cell.col), edge(board.top(), cell.row)), pos2(edge(board.left(), cell.col + 1), edge(board.top(), cell.row + 1)))
    }

    fn cell_at(&self, pos: Pos2) -> Option<Cell> {
        let board = self.board_rect;
        if !board.contains(pos) {
            return None;
        }
        let size = SIZE as f32;
        let col = (((pos.x - board.left()) * size / board.width()) as i32).min(SIZE as i32 - 1);
        let row = (((pos.y - board.top()) * size / board.height()) as i32).min(SIZE as i32 - 1);
        Some(Cell { col, row })
    }

    /// The text under the board: what the cursor is on or what the picked
    /// piece can do, or else what just happened; then what to do now.
    pub fn readout(&self) -> String {
        let view = self.view();
        let focus = self.describe_focus(&view);
        let first = if focus.is_empty() { self.describe_news(&view) } else { focus };
        first + &self.describe_prompt(&view)
    }

    // Actions

    fn act(&mut self, action: Action) {
        self.state = match action {
            Action::Players(players) => state::choose_players(&self.rules, &self.state, players),
            Action::Level(level) => state::choose_level(&self.rules, &self.state, level),
            Action::NewGame => state::new_game(&self.rules, &self.state),
        };
        saved::save_options(self.state.players, self.state.level);
    }

    fn pick(&mut self, cell: Cell) {
        self.dropped = None;
        self.state = state::pick(&self.rules, &self.state, cell);
    }

    // What the board says

    fn view(&self) -> View {
        let rules = &self.rules;
        let board = &self.state.board;
        let is_draw = state::is_draw(&self.state);
        let winner = state::winner_of(rules, &self.state);
        let is_over = is_draw || winner.is_some();
        let is_computers_turn = state::is_computers_turn(&self.state);
        let human_turn = if is_over || is_computers_turn { None } else { Some(self.state.turn) };
        let moves = if human_turn.is_some() { state::current_moves(rules, &self.state) } else { Vec::new() };
        let active = self.state.picked.filter(|_| human_turn.is_some());
        let targets = active.map_or(Vec::new(), |active| moves.iter().copied().filter(|mv| mv.from == active).collect());
        let directions = match active.and_then(|active| state::square_at(board, active)) {
            Some(piece) => (rules.forward_directions)(piece),
            None => Vec::new(),
        };
        View { counts: (rules.count_pieces)(board), winner, is_over, is_computers_turn, human_turn, moves, active, targets, directions }
    }

    /// Whether the piece on cell belongs to the player whose clicks count now.
    fn is_mine(&self, view: &View, cell: Cell) -> bool {
        let piece = state::square_at(&self.state.board, cell);
        view.human_turn.is_some_and(|turn| piece.is_some_and(|piece| piece.player == turn)) && self.state.chain.is_none_or(|chain| chain == cell)
    }

    /// The move to the square aimed at: under a dragged piece, the cursor or the mouse.
    fn aimed(&self, view: &View) -> Option<Move> {
        view.human_turn?;
        let aim = match self.drag {
            Some(drag) => drag.over,
            None => self.cursor.or(self.hovered),
        }?;
        view.targets.iter().copied().find(|mv| mv.to == aim)
    }

    fn result_shows(&self, view: &View) -> bool {
        view.is_over && self.over_for > RESULT_DELAY
    }

    /// "You" and "The computer" with 1 player, the colors with 2.
    fn name_of(&self, player: Player) -> String {
        match (self.state.players, player) {
            (2, _) => format!("{player:?}"),
            (_, Player::Yellow) => "You".into(),
            (_, Player::Blue) => "The computer".into(),
        }
    }

    fn title(&self, view: &View) -> String {
        match (view.winner, self.state.players) {
            (None, _) => "It’s a draw".into(),
            (Some(won), 2) => format!("{won:?} wins!"),
            (Some(Player::Yellow), _) => "You win!".into(),
            (Some(Player::Blue), _) => "The computer wins".into(),
        }
    }

    fn describe_end(&self, view: &View) -> String {
        let Some(winner) = view.winner else { return format!("{DRAW_TURNS} turns without a capture, with only kings moving.") };
        let loser = state::other_player(winner);
        let you = self.state.players == 1 && loser == Player::Yellow;
        match (state::has_pieces(&self.state.board, loser), you) {
            (false, true) => "You have no pieces left.".into(),
            (false, false) => format!("{} has no pieces left.", self.name_of(loser)),
            (true, true) => "You can’t move.".into(),
            (true, false) => format!("{} can’t move.", self.name_of(loser)),
        }
    }

    /// What the latest move did, such as "Blue took a yellow piece.".
    fn describe_news(&self, view: &View) -> String {
        let Some(last) = self.state.last_move.filter(|_| !view.is_over) else { return String::new() };
        let who = self.name_of(last.player);
        let did = match last.taken {
            Some(taken) => format!("{who} took {}", piece_name(taken)),
            None => format!("{who} moved"),
        };
        if last.crowned { format!("{did} and got a king. ") } else { format!("{did}. ") }
    }

    /// What to do now, or how the game ended.
    fn describe_prompt(&self, view: &View) -> String {
        if view.is_over {
            let title = self.title(view);
            let stop = if title.ends_with('!') { "" } else { "." };
            return format!("{title}{stop} {}", self.describe_end(view));
        }
        let one = self.state.players == 1;
        let turn = self.state.turn;
        let mut parts = Vec::new();
        if view.is_computers_turn {
            parts.push(if self.stuck_on == Some(self.state) {
                "The computer can’t find a move.".into()
            } else if self.state.chain.is_some() {
                "It jumps on…".into()
            } else {
                "The computer is thinking…".into()
            });
        } else if self.state.chain.is_some() {
            parts.push(if one { "Keep jumping with the same piece.".into() } else { format!("{} must keep jumping with the same piece.", self.name_of(turn)) });
        } else if view.moves.is_empty() {
            parts.push(if one { "You have no move.".into() } else { format!("{} has no move.", self.name_of(turn)) });
        } else if view.moves.iter().all(|mv| mv.captured.is_some()) {
            parts.push(if one { "You must jump.".into() } else { format!("{} must jump.", self.name_of(turn)) });
        } else if self.state.last_move.is_none() {
            parts.push(if one { "You play yellow and go first.".into() } else { "Yellow goes first.".into() });
        } else {
            parts.push(if one { "Your turn.".into() } else { format!("{}’s turn.", self.name_of(turn)) });
        }
        if self.state.quiet_turns >= DRAW_WARNING {
            parts.push(format!("A draw in {} turns without a capture.", DRAW_TURNS - self.state.quiet_turns));
        }
        parts.join(" ")
    }

    /// What the cursor is on, or what the picked piece can do.
    fn describe_focus(&self, view: &View) -> String {
        let aimed = self.aimed(view);
        if let Some(cursor) = self.cursor {
            let place = format!("Row {}, column {}", cursor.row + 1, cursor.col + 1);
            return match (aimed, state::square_at(&self.state.board, cursor)) {
                (Some(Move { captured: Some(captured), .. }), _) => format!("{place}: jump here, taking the piece on {}. ", name(captured)),
                (Some(_), _) => format!("{place}: move here. "),
                (None, Some(piece)) => format!("{place}: {}. ", piece_name(piece)),
                (None, None) => format!("{place}: empty. "),
            };
        }
        if view.active.and_then(|active| state::square_at(&self.state.board, active)).is_none() {
            return String::new();
        }
        match aimed {
            Some(Move { to, captured: Some(captured), .. }) => format!("Jump to {}, taking the piece on {}. ", name(to), name(captured)),
            Some(Move { to, .. }) => format!("Move to {}. ", name(to)),
            None if view.targets.is_empty() => "This piece can’t move now. ".into(),
            None if self.state.chain.is_some() => String::new(),
            None => "Click a marked square, or drag the piece there. ".into(),
        }
    }

    // Input

    fn start_cursor(&self, view: &View) -> Cell {
        view.active.or(view.moves.first().map(|mv| mv.from)).unwrap_or(CORNER)
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, direction) in ARROWS {
            if pressed(key) {
                self.cursor = Some(match self.cursor {
                    None => self.start_cursor(&self.view()),
                    Some(cursor) => {
                        let next = Cell { col: cursor.col + direction.col, row: cursor.row + direction.row };
                        if state::is_on_board(next) { next } else { cursor }
                    }
                });
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            let view = self.view();
            match self.cursor {
                _ if self.result_shows(&view) => self.act(Action::NewGame),
                None => self.cursor = Some(self.start_cursor(&view)),
                Some(cursor) => self.pick(cursor),
            }
        }
        if pressed(Key::Escape) {
            self.state = state::let_go(&self.state);
        }
    }

    /// Clicks and drags on the board.
    fn handle_mouse(&mut self, ui: &Ui, view: &View) {
        let (pos, pressed, released, moved) = ui.input(|input| {
            let pointer = &input.pointer;
            (pointer.latest_pos(), pointer.primary_pressed(), pointer.primary_released(), pointer.delta() != Vec2::ZERO)
        });
        let under = pos.and_then(|pos| self.cell_at(pos));
        self.hovered = under;
        if (moved && under.is_some()) || (pressed && under.is_none()) {
            self.cursor = None;
        }
        if self.result_shows(view) {
            self.press = None;
            self.drag = None;
            return;
        }
        if pressed && let (Some(pos), Some(cell)) = (pos, under) {
            let on_piece = self.is_mine(view, cell) && view.is_movable(cell);
            self.press = Some(Press { cell, pos, on_piece, dragging: false });
        }
        if let (Some(mut press), Some(pos)) = (self.press, pos) {
            let offset = pos - press.pos;
            if !press.dragging && press.on_piece && offset.length() >= DRAG_START {
                press.dragging = true;
                if self.state.picked != Some(press.cell) {
                    self.pick(press.cell);
                }
            }
            if press.dragging {
                self.drag = Some(Drag { from: press.cell, offset, over: under });
            }
            self.press = Some(press);
        }
        if released && let Some(press) = self.press.take() {
            if press.dragging {
                let drag = self.drag.take();
                let before = self.state.last_move;
                if let Some(cell) = under.filter(|&cell| cell != press.cell) {
                    self.state = state::drop(&self.rules, &self.state, press.cell, cell);
                    self.dropped = Some((press.cell, cell));
                }
                if self.state.last_move == before
                    && let Some(drag) = drag
                {
                    // It can't go there: it slides back.
                    self.returning = Some((press.cell, drag.offset, 0.0));
                }
            } else if under == Some(press.cell) {
                self.pick(press.cell);
            }
        }
    }

    // Time

    /// Moves the animations on, and lets the computer play. Returns whether
    /// anything is still changing.
    fn animate(&mut self, seconds: f32, view: &View) -> bool {
        self.clock += seconds;
        let last = self.state.last_move;
        let count = last.map_or(0, |last| last.count);
        if count != self.seen_count {
            self.seen_count = count;
            self.move_age = 0.0;
        } else {
            self.move_age += seconds;
        }

        let mut fading = false;
        for cell in state::cells() {
            let (row, col) = (cell.row as usize, cell.col as usize);
            let is_last = last.is_some_and(|last| last.mv.from == cell || last.mv.to == cell);
            let before = (self.last_fade[row][col], self.lift[row][col]);
            self.last_fade[row][col] = approach(before.0, if is_last { 1.0 } else { 0.0 }, seconds / 0.16);
            self.lift[row][col] = approach(before.1, if view.active == Some(cell) { 1.0 } else { 0.0 }, seconds / 0.12);
            fading |= (self.last_fade[row][col], self.lift[row][col]) != before;
        }
        for (fade, player) in self.turn_fade.iter_mut().zip(PLAYERS) {
            let before = *fade;
            *fade = approach(before, if self.state.turn == player && !view.is_over { 1.0 } else { 0.0 }, seconds / 0.16);
            fading |= *fade != before;
        }
        if view.active != self.arrows_for {
            self.arrows_for = view.active;
            self.arrows_age = 0.0;
        } else {
            self.arrows_age += seconds;
        }
        if let Some((cell, offset, age)) = self.returning {
            self.returning = (age + seconds < DROP_TIME).then_some((cell, offset, age + seconds));
        }
        self.over_for = if view.is_over { self.over_for + seconds } else { 0.0 };

        let moving = self.move_age < CROWN_DELAY + 0.1 + CROWN_TIME + 0.05;
        let waiting = view.is_over && self.over_for <= RESULT_DELAY + 0.05;
        let pulsing = !view.targets.is_empty() || self.arrows_age < 0.2;
        let thinking = self.think(seconds, view);
        fading || moving || waiting || pulsing || thinking || self.returning.is_some() || self.drag.is_some()
    }

    /// The computer works out its move at once, so that an error in a step
    /// shows straight away, and makes it a moment later. Returns whether it's
    /// still thinking.
    fn think(&mut self, seconds: f32, view: &View) -> bool {
        if !view.is_computers_turn || view.is_over {
            self.plan_for = None;
            return false;
        }
        if self.plan_for != Some(self.state) {
            self.plan_for = Some(self.state);
            self.plan = state::computer_move(&self.rules, &self.state, self.random.next_f64());
            self.thinking = 0.0;
        }
        self.thinking += seconds;
        if self.stuck_on == Some(self.state) {
            return false;
        }
        let delay = if self.state.chain.is_some() { HOP_DELAY } else { COMPUTER_DELAY };
        if self.thinking < delay {
            return true;
        }
        if let Some(mv) = self.plan {
            let before = self.state;
            self.state = state::computer(&self.rules, &self.state, mv);
            if self.state != before {
                self.dropped = None;
                return true;
            }
        }
        self.stuck_on = Some(self.state);
        false
    }

    // Drawing

    /// The piece counts on the right of the title, each with a piece beside
    /// its name, and a line under the one whose turn it is.
    fn draw_stats(&self, ui: &Ui, column: Rect, counts: PieceCounts) -> f32 {
        let badges = PLAYERS.map(|player| move |painter: &Painter, rect: Rect| pieces::draw_badge(painter, Piece { player, is_king: false }, rect, 5.0, rect.width() - 2.0));
        let stats: Vec<ui::Stat> = PLAYERS
            .into_iter()
            .enumerate()
            .map(|(index, player)| {
                let label = if self.state.players == 1 && player == Player::Blue { "Computer".to_owned() } else { self.name_of(player) };
                ui::Stat::new(label, counts.of(player).to_string()).icon(20.0, &badges[index]).min_width(88.0).active(self.turn_fade[index])
            })
            .collect();
        ui::header_stats(ui, column, "Checkers", &stats)
    }

    fn draw_squares(&self, painter: &Painter) {
        let last_corner = SIZE as i32 - 1;
        for cell in state::cells() {
            let rect = self.square_rect(cell);
            let (row, col) = (cell.row as usize, cell.col as usize);
            let color = if self.dark[row][col] { theme::mix(SQUARE_DARK, SQUARE_LAST, self.last_fade[row][col]) } else { SQUARE_LIGHT };
            let round = |is_corner: bool| if is_corner { 6 } else { 0 };
            let (left, top, right, bottom) = (cell.col == 0, cell.row == 0, cell.col == last_corner, cell.row == last_corner);
            let radius = CornerRadius { nw: round(left && top), ne: round(right && top), sw: round(left && bottom), se: round(right && bottom) };
            painter.rect_filled(rect, radius, color);
        }
    }

    /// Where the picked piece may go: a dashed green ring with a dot inside,
    /// pulsing, or a solid white one on the square aimed at.
    fn draw_target(&self, painter: &Painter, mv: Move, aimed: bool, square: f32) {
        let center = self.square_rect(mv.to).center();
        let scale = if aimed {
            1.0
        } else {
            let phase = (self.clock / PULSE_TIME) % 2.0;
            1.0 + 0.12 * theme::ease_in_out(if phase < 1.0 { phase } else { 2.0 - phase })
        };
        let radius = (square * 0.26 - 1.5) * scale;
        let dot = square * 0.066 * scale;
        if aimed {
            pieces::ring(painter, center, radius, 3.0 * scale, theme::WHITE);
            painter.circle_filled(center, dot, theme::WHITE);
        } else {
            ui::dashed_circle(painter, center, radius, Stroke::new(3.0 * scale, theme::GREEN), 6.5 * scale, 4.5 * scale, false);
            painter.circle_filled(center, dot, theme::GREEN);
        }
    }

    /// Which pieces go on top: dragged, then moving, then picked up.
    fn layer_of(&self, view: &View, cell: Cell) -> u8 {
        if self.drag.is_some_and(|drag| drag.from == cell) {
            return 5;
        }
        if self.state.last_move.is_some_and(|last| last.mv.to == cell) && self.move_age < HOP_TIME {
            return 3;
        }
        if view.active == Some(cell) || self.returning.is_some_and(|(from, _, _)| from == cell) {
            return 2;
        }
        0
    }

    fn draw_pieces(&self, painter: &Painter, view: &View, square: f32) {
        let board = &self.state.board;
        // The piece a jump just took, fading out where it was.
        if let Some(last) = self.state.last_move
            && let (Some(taken), Some(captured)) = (last.taken, last.mv.captured)
            && state::square_at(board, captured).is_none()
        {
            let fade = theme::ease_in((self.move_age - GONE_DELAY) / GONE_TIME);
            let center = self.square_rect(captured).center();
            pieces::draw_piece(painter, taken, center, square * PIECE * (1.0 - 0.7 * fade), Look { alpha: 1.0 - fade, ..Look::SOLID });
        }
        let aimed = self.aimed(view);
        let mut layers: Vec<(u8, Cell, Piece)> = state::cells().filter_map(|cell| state::square_at(board, cell).map(|piece| (self.layer_of(view, cell), cell, piece))).collect();
        layers.sort_by_key(|&(layer, _, _)| layer);
        for (_, cell, piece) in layers {
            self.draw_piece(painter, view, cell, piece, square, aimed);
        }
    }

    /// A piece, sliding or hopping into place after a move, crowned, picked up
    /// or dragged.
    fn draw_piece(&self, painter: &Painter, view: &View, cell: Cell, piece: Piece, square: f32, aimed: Option<Move>) {
        let mut center = self.square_rect(cell).center();
        let mut scale = 1.0 + 0.08 * theme::ease_out(self.lift[cell.row as usize][cell.col as usize]);
        let mut lifted = view.active == Some(cell);
        let mut crown = 1.0;
        if let Some(last) = self.state.last_move
            && last.mv.to == cell
        {
            let from = last.mv.from;
            let age = self.move_age;
            let delay = if self.dropped == Some((from, cell)) {
                scale = 1.18 - 0.18 * theme::ease_out(age / DROP_TIME);
                CROWN_DELAY
            } else {
                let hopping = last.mv.captured.is_some();
                let t = age / if hopping { HOP_TIME } else { SLIDE_TIME };
                center += vec2((from.col - cell.col) as f32, (from.row - cell.row) as f32) * square * (1.0 - move_ease(t));
                if hopping && t < 1.0 {
                    scale *= 1.0 + 0.3 * if t < 0.5 { move_ease(t * 2.0) } else { 1.0 - move_ease(t * 2.0 - 1.0) };
                }
                CROWN_DELAY + if hopping { 0.1 } else { 0.0 }
            };
            if last.crowned && piece.is_king {
                crown = crown_ease((age - delay) / CROWN_TIME);
            }
        }
        if let Some((from, offset, age)) = self.returning
            && from == cell
        {
            center += offset * (1.0 - theme::ease_out(age / DROP_TIME));
        }
        if let Some(drag) = self.drag
            && drag.from == cell
        {
            center += drag.offset;
            scale = 1.18;
            lifted = true;
        }

        let movable = view.human_turn.is_some_and(|turn| piece.player == turn) && view.is_movable(cell);
        if movable && !lifted {
            // The pieces that can move now wear a soft ring.
            pieces::ring(painter, center, (square * 0.45 - 1.5) * scale, 3.0, Color32::from_white_alpha(71));
        }
        if lifted {
            pieces::ring(painter, center, (square * 0.43 - 1.5) * scale, 3.0, theme::WHITE);
        }
        let taken = aimed.is_some_and(|mv| mv.captured == Some(cell));
        let bright = movable && !lifted && self.hovered == Some(cell) && self.drag.is_none() && self.cursor.is_none();
        let look = Look { alpha: if taken { 0.55 } else { 1.0 }, crown, shadow: Some(lifted), bright };
        pieces::draw_piece(painter, piece, center, square * PIECE * scale, look);
        if taken {
            // A cross on the piece the jump would take.
            let unit = square * 0.46 * scale / 24.0;
            let stroke = Stroke::new(3.5 * unit, theme::WHITE);
            for (a, b) in [((7.5, 7.5), (16.5, 16.5)), ((16.5, 7.5), (7.5, 16.5))] {
                let [a, b] = [a, b].map(|(x, y): (f32, f32)| center + vec2(x - 12.0, y - 12.0) * unit);
                painter.line_segment([a, b], stroke);
                painter.circle_filled(a, stroke.width / 2.0, theme::WHITE);
                painter.circle_filled(b, stroke.width / 2.0, theme::WHITE);
            }
        }
        if lifted && view.active == Some(cell) {
            self.draw_arrows(painter, &view.directions, center, square * scale);
        }
    }

    /// Small arrows at the corners of the picked piece: the ways it may go.
    fn draw_arrows(&self, painter: &Painter, directions: &[Direction], center: Pos2, square: f32) {
        let alpha = 0.85 * theme::ease_out(self.arrows_age / 0.16);
        let color = Color32::from_white_alpha((255.0 * alpha) as u8);
        let (width, height) = (square * 0.2, square * 0.15);
        for direction in directions {
            let way = vec2(direction.col.signum() as f32, direction.row.signum() as f32);
            if way == Vec2::ZERO {
                continue;
            }
            let along = way.normalized();
            let across = along.rot90();
            let middle = center + way * square * 0.4;
            let points = vec![middle + along * height / 2.0, middle - along * height / 2.0 + across * width / 2.0, middle - along * height / 2.0 - across * width / 2.0];
            painter.add(kit::egui::Shape::convex_polygon(points, color, Stroke::NONE));
        }
    }

    /// The panel over the board when the game ends, with the winner's king.
    /// Returns true when its button is clicked.
    fn result_panel(&self, ui: &mut Ui, view: &View) -> bool {
        let lines = [self.describe_end(view)];
        let title = self.title(view);
        let drawing = view.winner.map(|_| vec2(48.0, 48.0));
        let shown = ui::result_panel_with(ui, self.board_rect, &ui::Panel { title: &title, lines: &lines, drawing, buttons: &["Play again"], ..ui::Panel::default() });
        if let Some(winner) = view.winner {
            pieces::draw_badge(ui.painter(), Piece { player: winner, is_king: true }, shown.drawing, 10.0, 40.0);
        }
        shown.clicked.is_some()
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);

        // Sizes: the board gets whatever room the header, two lines of readout and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let below = 10.0 + 22.0 + 44.0 + 8.0 + 40.0 + 12.0 + 40.0;
        let size = (area.bottom() - (area.top() + 66.0 + 14.0 + 10.0) - below).min(area.width() - 20.0).clamp(200.0, 560.0).floor();
        let column = Rect::from_min_size(pos2(area.center().x - size / 2.0 - 10.0, area.top()), vec2(size + 20.0, area.height()));
        let top = area.top() + 66.0 + 14.0;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 10.0), vec2(size, size));
        self.board_rect = board;
        let response = ui.interact(board, ui.id().with("board"), Sense::click_and_drag());

        let view = self.view();
        self.handle_mouse(ui, &view);
        let view = self.view();
        let busy = self.animate(seconds, &view);
        // The computer may have moved: look again.
        let view = self.view();

        if response.hovered() {
            if self.drag.is_some() {
                ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
            } else if let Some(cell) = self.hovered
                && view.human_turn.is_some()
                && (view.is_movable(cell) || view.targets.iter().any(|mv| mv.to == cell))
            {
                ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
            } else if view.is_computers_turn {
                ui.ctx().set_cursor_icon(CursorIcon::Progress);
            }
        }

        self.draw_stats(ui, column, view.counts);
        let painter = ui.painter();
        ui::board_frame(painter, board);
        if self.cursor.is_some() {
            ui::outline(painter, board.expand(16.0), 19.0, 3.0, theme::ACCENT);
        }
        self.draw_squares(painter);
        let square = size / SIZE as f32;
        let aimed = self.aimed(&view);
        for &mv in &view.targets {
            self.draw_target(painter, mv, aimed.is_some_and(|aimed| aimed.to == mv.to), square);
        }
        self.draw_pieces(&painter.with_clip_rect(board), &view, square);
        if let Some(cursor) = self.cursor {
            let rect = self.square_rect(cursor);
            ui::outline(painter, rect.expand(1.0), rect.width() * 0.12 + 1.0, 3.0, theme::WHITE);
        }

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
        if self.result_shows(&view) && self.result_panel(ui, &view) {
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
