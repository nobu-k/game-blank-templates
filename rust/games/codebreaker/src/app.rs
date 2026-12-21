//! Code Breaker on the screen: the board, the numbers, the colors to pick and the buttons.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::HashMap;
use std::f32::consts::PI;
use std::time::Duration;

use kit::egui::{
    Align, Align2, Color32, Direction, Key, Layout, Modifiers, Painter, Pos2, Rect, RichText, Sense, Stroke, StrokeKind, TextWrapMode,
    Ui, UiBuilder, WidgetInfo, WidgetType, pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{Random, theme};

use crate::model::{Answer, CODE_LENGTH, COLORS, Code, GameState, MAX_GUESSES, Status};
use crate::pegs::{self, describe_code, draw_peg};
use crate::{Rules, saved, state};

/// The board is as wide as the web version's, and its rows as tall as fit, within these.
const WIDTH: f32 = 432.0;
const SMALLEST_ROW: f32 = 26.0;
const LARGEST_ROW: f32 = 44.0;
/// How much room the readout, the colors and the buttons take under the board.
const BELOW_BOARD: f32 = 204.0;
/// The buttons to pick colors with are this tall, with room for the key's number.
const PALETTE_HEIGHT: f32 = 48.0;

// How long things take to show, in seconds.
const POP_SECONDS: f32 = 0.18;
const MARK_SECONDS: f32 = 0.24;
const MARK_DELAY: f32 = 0.09;
const REVEAL_SECONDS: f32 = 0.32;
const REVEAL_DELAY: f32 = 0.11;
const PULSE_SECONDS: f32 = 0.9;
const RESULT_DELAY: f32 = 0.5;

const BLACK: Color32 = Color32::BLACK;

fn guesses(amount: usize) -> String {
    if amount == 1 { "1 guess".to_owned() } else { format!("{amount} guesses") }
}

/// A count the screen can draw: a whole number from 0 to CODE_LENGTH.
fn marker_count(value: usize) -> usize {
    value.min(CODE_LENGTH)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Marker {
    Right,
    Wrong,
    None,
}

/// A dot for each peg in the right place, then a ring for each one in the wrong place.
fn marker_kinds(answer: Option<Answer>) -> [Marker; CODE_LENGTH] {
    let right = answer.map_or(0, |answer| marker_count(answer.right_place));
    let wrong = answer.map_or(0, |answer| marker_count(answer.wrong_place)).min(CODE_LENGTH - right);
    std::array::from_fn(|index| {
        if index < right {
            Marker::Right
        } else if index < right + wrong {
            Marker::Wrong
        } else {
            Marker::None
        }
    })
}

fn progress(age: f32, seconds: f32) -> f32 {
    (age / seconds).clamp(0.0, 1.0)
}

/// Goes from 0 a little past 1 and back, like the web version's pop.
fn overshoot(t: f32) -> f32 {
    1.0 + 2.2 * (t - 1.0).powi(3) + 1.2 * (t - 1.0).powi(2)
}

/// A piece of the line under the board: text, or a marker drawn in the text.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece {
    Text(String),
    Dot,
    Ring,
}

enum Action {
    Add(usize),
    Remove,
    Check,
    GiveUp,
    NewGame,
    ShowPossible(bool),
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    show_possible: bool,
    /// Every code there is, made the first time the Possible number shows.
    codes: Option<Vec<Code>>,
    /// How many codes are still possible, and the round and guesses that's for.
    possible: Option<((u32, usize), usize)>,
    /// Seconds since the game opened, and when each peg and each row's markers appeared.
    clock: f32,
    peg_born: HashMap<(u32, usize, usize, usize), f32>,
    marks_born: HashMap<(u32, usize), f32>,
    revealed_at: Option<f32>,
    over_for: f32,
    board_rect: Rect,
    pick_rects: Vec<Rect>,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let code = state::new_code(&rules, &mut || random.next_f64());
        App {
            rules,
            random,
            state: state::start_game(code, saved::load_best(), 0),
            show_possible: saved::load_show_possible(),
            codes: None,
            possible: None,
            clock: 0.0,
            peg_born: HashMap::new(),
            marks_born: HashMap::new(),
            revealed_at: None,
            over_for: 0.0,
            board_rect: Rect::NOTHING,
            pick_rects: Vec::new(),
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// For tests: start from a code that is known.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// Where the button for a color was drawn last time.
    pub fn pick_rect(&self, color: usize) -> Rect {
        self.pick_rects.get(color).copied().unwrap_or(Rect::NOTHING)
    }

    pub fn show_possible(&self) -> bool {
        self.show_possible
    }

    fn is_playing(&self) -> bool {
        self.state.status == Status::Playing
    }

    pub fn result_shows(&self) -> bool {
        !self.is_playing() && self.over_for > RESULT_DELAY
    }

    pub fn add(&mut self, color: usize) {
        self.state = state::add(&self.rules, &self.state, color);
    }

    pub fn remove(&mut self) {
        self.state = state::remove(&self.rules, &self.state);
    }

    pub fn check(&mut self) {
        let before = self.state.best;
        self.state = state::check(&self.rules, &self.state);
        if self.state.best != before {
            saved::save_best(self.state.best);
        }
    }

    pub fn give_up(&mut self) {
        self.state = state::give_up(&self.state);
    }

    pub fn new_game(&mut self) {
        let random = &mut self.random;
        let code = state::new_code(&self.rules, &mut || random.next_f64());
        self.state = state::new_game(&self.state, code);
    }

    pub fn choose_show_possible(&mut self, show: bool) {
        self.show_possible = show;
        saved::save_show_possible(show);
    }

    /// How many codes fit every answer so far.
    pub fn possible_count(&mut self) -> usize {
        let codes = self.codes.get_or_insert_with(|| (self.rules.all_codes)(CODE_LENGTH, COLORS));
        let key = (self.state.round, self.state.history.len());
        match self.possible {
            Some((made_for, count)) if made_for == key => count,
            _ => {
                let count = (self.rules.still_possible)(codes, &self.state.history).len();
                self.possible = Some((key, count));
                count
            }
        }
    }

    /// The line under the board: what just happened, or what to do next.
    pub fn readout(&self) -> Vec<Piece> {
        let history = &self.state.history;
        let text = |text: String| vec![Piece::Text(text)];
        match self.state.status {
            Status::Won => return text(format!("Cracked in {}!", guesses(history.len()))),
            Status::Lost => return text("Out of guesses. That was the code.".into()),
            Status::GaveUp => return text("That was the code. Try another one!".into()),
            Status::Playing => {}
        }
        let guess = &self.state.guess;
        if !guess.is_empty() {
            let names = describe_code(guess);
            let picked = names[..1].to_uppercase() + &names[1..];
            if (self.rules.is_complete)(guess) {
                return text(format!("{picked}: press Check."));
            }
            return match CODE_LENGTH.checked_sub(guess.len()) {
                Some(left) if left > 0 => text(format!("{picked}: {left} more to pick.")),
                _ => text(format!("{picked}.")),
            };
        }
        let Some(last) = history.last() else { return text(format!("Pick {CODE_LENGTH} colors, then press Check.")) };
        let right = marker_count(last.answer.right_place);
        let wrong = marker_count(last.answer.wrong_place);
        if right + wrong == 0 {
            return text(format!("Guess {}: none of these colors is in the code.", history.len()));
        }
        vec![
            Piece::Text(format!("Guess {}: ", history.len())),
            Piece::Dot,
            Piece::Text(format!(" {right} right place, ")),
            Piece::Ring,
            Piece::Text(format!(" {wrong} wrong place")),
        ]
    }

    /// The readout as plain text, with ● for a dot and ○ for a ring.
    pub fn readout_text(&self) -> String {
        self.readout()
            .into_iter()
            .map(|piece| match piece {
                Piece::Text(text) => text,
                Piece::Dot => "●".into(),
                Piece::Ring => "○".into(),
            })
            .collect()
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (color, key) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6].into_iter().enumerate() {
            if pressed(key) {
                self.add(color);
            }
        }
        if pressed(Key::Backspace) || pressed(Key::Delete) {
            self.remove();
        }
        if pressed(Key::Enter) {
            self.check();
        }
    }

    /// The pegs in each row: the checked guesses, then the one being made.
    fn rows(&self) -> Vec<Code> {
        let mut rows: Vec<Code> =
            self.state.history.iter().take(MAX_GUESSES).map(|turn| turn.guess.iter().take(CODE_LENGTH).copied().collect()).collect();
        if self.is_playing() && rows.len() < MAX_GUESSES {
            rows.push(self.state.guess.iter().take(CODE_LENGTH).copied().collect());
        }
        rows
    }

    /// Notes when pegs and markers appear. Returns whether anything is still moving.
    fn animate(&mut self, seconds: f32) -> bool {
        self.clock += seconds;
        let round = self.state.round;
        let mut pegs = HashMap::new();
        for (row, colors) in self.rows().iter().enumerate() {
            for (index, &color) in colors.iter().enumerate() {
                let key = (round, row, index, color);
                pegs.insert(key, self.peg_born.get(&key).copied().unwrap_or(self.clock));
            }
        }
        self.peg_born = pegs;
        let marks: HashMap<(u32, usize), f32> = (0..self.state.history.len())
            .map(|row| ((round, row), self.marks_born.get(&(round, row)).copied().unwrap_or(self.clock)))
            .collect();
        self.marks_born = marks;
        if self.is_playing() {
            self.revealed_at = None;
        } else if self.revealed_at.is_none() {
            self.revealed_at = Some(self.clock);
        }
        self.over_for = if self.is_playing() { 0.0 } else { self.over_for + seconds };

        let young = |born: f32, seconds: f32| self.clock - born < seconds;
        self.peg_born.values().any(|born| young(*born, POP_SECONDS))
            || self.marks_born.values().any(|born| young(*born, MARK_DELAY * 3.0 + MARK_SECONDS))
            || self.revealed_at.is_some_and(|born| young(born, REVEAL_DELAY * 3.0 + REVEAL_SECONDS))
            || (!self.is_playing() && self.over_for < RESULT_DELAY + 0.1)
    }

    fn age(&self, born: Option<f32>) -> f32 {
        born.map_or(f32::INFINITY, |born| self.clock - born)
    }

    fn draw_board(&self, painter: &Painter, board: Rect, row: f32) {
        let state = &self.state;
        let peg = row * 0.8;
        let gap = row * 0.22;
        // Columns: the row number, four pegs and the markers, centered on the board.
        let width = 20.0 + 5.0 * peg + 7.5 * gap;
        let left = board.center().x - width / 2.0;
        let number_right = left + gap + 20.0;
        let column_x = |index: usize| number_right + gap + index as f32 * (peg + gap) + peg / 2.0;

        // The hidden code, behind a lock until the game ends.
        let revealed = !self.is_playing();
        let middle = board.top() + (row - 1.0) / 2.0;
        let lock = Rect::from_min_size(pos2(number_right - 18.0, middle - 9.0), vec2(18.0, 18.0));
        pegs::draw_lock(painter, lock, revealed, if revealed { theme::YELLOW } else { theme::mix(theme::BOARD, theme::WHITE, 0.5) });
        for index in 0..CODE_LENGTH {
            let center = pos2(column_x(index), middle);
            match state.code.get(index) {
                Some(&color) if revealed => {
                    let t = theme::ease_out_cubic(progress(self.age(self.revealed_at) - index as f32 * REVEAL_DELAY, REVEAL_SECONDS));
                    draw_peg(painter, Some(color), center, peg, vec2((t * PI / 2.0).sin(), 1.0), 1.0);
                }
                _ => draw_cover(painter, center, peg),
            }
        }
        let line_y = (board.top() + row + gap - 1.0).round() + 0.5;
        painter.line_segment([pos2(left, line_y), pos2(left + width, line_y)], Stroke::new(1.0, theme::BOARD_LINE));

        let rows = self.rows();
        let current = if self.is_playing() { Some(state.history.len()) } else { None };
        let top = board.top() + row + 1.75 * gap;
        let current_row = theme::mix(theme::BOARD, theme::WHITE, 0.08);
        for number in 0..MAX_GUESSES {
            let row_top = top + number as f32 * row;
            let center_y = row_top + row / 2.0;
            let is_current = current == Some(number);
            let background = if is_current { current_row } else { theme::BOARD };
            if is_current {
                painter.rect_filled(Rect::from_min_size(pos2(left, row_top), vec2(width, row)), row / 2.0, current_row);
            }
            let number_color = if is_current { theme::WHITE } else { theme::mix(theme::BOARD, theme::WHITE, 0.4) };
            painter.text(pos2(number_right, center_y), Align2::RIGHT_CENTER, (number + 1).to_string(), ui::bold(13.0), number_color);
            let colors = rows.get(number).cloned().unwrap_or_default();
            for index in 0..CODE_LENGTH {
                let center = pos2(column_x(index), center_y);
                draw_hole(painter, center, peg, theme::mix(background, BLACK, if is_current { 0.2 } else { 0.3 }));
                if is_current && index == state.guess.len() {
                    self.draw_next(painter, center, peg, background);
                }
                if let Some(&color) = colors.get(index) {
                    let born = self.peg_born.get(&(state.round, number, index, color)).copied();
                    let t = progress(self.age(born), POP_SECONDS);
                    let scale = 0.4 + 0.6 * overshoot(t);
                    painter.circle_filled(center + vec2(0.0, 1.0), peg / 2.0 * scale, theme::mix(background, BLACK, 0.5 * t));
                    draw_peg(painter, Some(color), center, peg, vec2(scale, scale), (t * 2.0).min(1.0));
                }
            }
            let answer = state.history.get(number).map(|turn| turn.answer);
            let born = self.marks_born.get(&(state.round, number)).copied();
            self.draw_markers(painter, pos2(column_x(4), center_y), peg, marker_kinds(answer), background, born);
        }
    }

    /// The ring around the hole where the next peg goes. It pulses.
    fn draw_next(&self, painter: &Painter, center: Pos2, peg: f32, background: Color32) {
        let phase = (self.clock / PULSE_SECONDS) % 2.0;
        let t = if phase <= 1.0 { phase } else { 2.0 - phase };
        let alpha = 0.6 - 0.4 * (1.0 - (PI * t).cos()) / 2.0;
        painter.circle_stroke(center, peg / 2.0 + 1.0, Stroke::new(2.0, theme::mix(background, theme::WHITE, alpha)));
    }

    fn draw_markers(&self, painter: &Painter, center: Pos2, peg: f32, kinds: [Marker; CODE_LENGTH], background: Color32, born: Option<f32>) {
        let size = peg * 0.32;
        let spread = peg * 0.23;
        for (index, kind) in kinds.into_iter().enumerate() {
            let spot = center + vec2(if index % 2 == 1 { spread } else { -spread }, if index >= 2 { spread } else { -spread });
            if kind == Marker::None {
                painter.circle_filled(spot, size / 2.0 * 0.45, theme::mix(background, theme::WHITE, 0.16));
                continue;
            }
            let t = progress(self.age(born) - index as f32 * MARK_DELAY, MARK_SECONDS);
            let scale = 0.2 + 0.8 * theme::ease_out_cubic(t);
            let color = theme::mix(background, pegs::WHITE, t);
            if kind == Marker::Right {
                painter.circle_filled(spot, size / 2.0 * scale, color);
            } else {
                let width = (peg * 0.06 + 0.75) * scale;
                painter.circle_stroke(spot, size / 2.0 * scale - width / 2.0, Stroke::new(width, color));
            }
        }
    }

    fn draw_readout(&self, ui: &Ui, mut x: f32, y: f32) {
        let painter = ui.painter();
        let line = ui.painter().layout_no_wrap("G".into(), ui::regular(16.0), Color32::WHITE).size().y;
        for piece in self.readout() {
            let middle = pos2(x + 6.0, y + line / 2.0 + 1.0);
            match piece {
                Piece::Text(text) => {
                    x = painter.text(pos2(x, y), Align2::LEFT_TOP, text, ui::regular(16.0), theme::MUTED).right();
                }
                Piece::Dot => {
                    painter.circle_filled(middle, 6.0, theme::TEXT);
                    x += 12.0;
                }
                Piece::Ring => {
                    painter.circle_stroke(middle, 5.0, Stroke::new(2.0, theme::TEXT));
                    x += 12.0;
                }
            }
        }
    }
}

/// A covered place of the hidden code, with a question mark.
fn draw_cover(painter: &Painter, center: Pos2, peg: f32) {
    let cover = Rect::from_center_size(center, vec2(peg, peg));
    let radius = peg * 0.28;
    painter.rect_filled(cover, radius, theme::mix(theme::BOARD_LINE, BLACK, 0.25));
    painter.rect_filled(Rect::from_min_max(cover.min, cover.max - vec2(0.0, 2.0)), radius, theme::BOARD_LINE);
    painter.text(center, Align2::CENTER_CENTER, "?", ui::bold((peg * 0.55).round()), theme::mix(theme::BOARD_LINE, theme::WHITE, 0.45));
}

/// An empty hole, darker along its top edge.
fn draw_hole(painter: &Painter, center: Pos2, peg: f32, color: Color32) {
    painter.circle_filled(center, peg / 2.0, theme::mix(color, BLACK, 0.35));
    painter.circle_filled(center + vec2(0.0, 1.0), peg / 2.0 - 1.0, color);
}

/// A button drawn by paint, with the look of the other buttons. Returns whether it was clicked.
fn drawn_button(ui: &mut Ui, rect: Rect, id: &str, enabled: bool, label: String, paint: impl FnOnce(&Painter, Rect)) -> bool {
    let response = ui.interact(rect, ui.id().with(id), if enabled { Sense::click() } else { Sense::hover() });
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &label));
    let mut painter = ui.painter().clone();
    if !enabled {
        painter.multiply_opacity(ui.visuals().disabled_alpha());
    }
    let hovered = enabled && response.hovered();
    let pressed = enabled && response.is_pointer_button_down_on();
    painter.rect_filled(rect, 10.0, if pressed { theme::PAGE } else { theme::CONTROL });
    painter.rect_stroke(rect, 10.0, Stroke::new(1.0, if hovered { theme::ACCENT } else { theme::CONTROL_EDGE }), StrokeKind::Inside);
    paint(&painter, rect);
    enabled && response.clicked()
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        let moving = self.animate(seconds);
        self.handle_keys(ui);

        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let width = area.width().min(WIDTH);
        let column = Rect::from_min_size(pos2(area.center().x - width / 2.0, area.top()), vec2(width, area.height()));
        let mut stats = vec![
            ui::Stat::new("Guesses", self.state.history.len().to_string()).suffix(format!("/{MAX_GUESSES}")),
            ui::Stat::new("Best", self.state.best.map_or("–".to_owned(), |best| best.to_string())),
        ];
        if self.show_possible {
            stats.push(ui::Stat::new("Possible", ui::thousands(self.possible_count() as i64)));
        }
        let top = ui::header_stats(ui, column, "Code Breaker", &stats);

        // The board: the code on top, and a row for every guess. Rows get the height that is left.
        let row = ((area.bottom() - BELOW_BOARD - 10.0 - (top + 24.0)) / 11.385).clamp(SMALLEST_ROW, LARGEST_ROW);
        let gap = row * 0.22;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), vec2(width - 20.0, 11.0 * row + 1.75 * gap));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);
        let frame = board.expand(10.0);
        self.draw_board(ui.painter(), board, row);
        self.draw_readout(ui, frame.left(), frame.bottom() + 12.0);

        // The colors to pick, the button to take a peg back, and Check.
        let mut action = None;
        let playing = self.is_playing();
        let y = frame.bottom() + 49.0;
        let unit = ((width - 7.0 * 6.0) / 8.75).min(56.0);
        let check_width = (unit * 1.75).min(104.0);
        let left = column.center().x - (7.0 * unit + check_width + 7.0 * 6.0) / 2.0;
        let slot = |index: usize, width: f32| Rect::from_min_size(pos2(left + index as f32 * (unit + 6.0), y), vec2(width, PALETTE_HEIGHT));
        self.pick_rects = (0..COLORS).map(|color| slot(color, unit)).collect();
        for color in 0..COLORS {
            let label = format!("{} (key {})", pegs::color_name(color), color + 1);
            let clicked = drawn_button(ui, slot(color, unit), &format!("pick {color}"), playing, label, |painter, rect| {
                // The peg, and the key's number under it, in the middle of the button.
                let size = 26f32.min(unit * 0.85);
                let top = rect.top() + (PALETTE_HEIGHT - size - 3.0 - 11.0) / 2.0;
                draw_peg(painter, Some(color), pos2(rect.center().x, top + size / 2.0), size, vec2(1.0, 1.0), 1.0);
                let key = pos2(rect.center().x, top + size + 3.0 + 5.5);
                painter.text(key, Align2::CENTER_CENTER, (color + 1).to_string(), ui::regular(11.0), theme::MUTED);
            });
            if clicked {
                action = Some(Action::Add(color));
            }
        }
        let can_remove = playing && !self.state.guess.is_empty();
        let back = drawn_button(ui, slot(6, unit), "back", can_remove, "Take back the last peg (Backspace)".into(), |painter, rect| {
            pegs::draw_back(painter, Rect::from_center_size(rect.center(), vec2(22.0, 22.0)), theme::TEXT);
        });
        if back {
            action = Some(Action::Remove);
        }
        let can_check = playing && (self.rules.is_complete)(&self.state.guess);
        let check_rect = slot(7, check_width);
        let builder = UiBuilder::new().max_rect(check_rect).layout(Layout::centered_and_justified(Direction::TopDown));
        let check = ui.scope_builder(builder, |ui| {
            // A narrow window leaves little room around the word.
            ui.style_mut().wrap_mode = Some(TextWrapMode::Extend);
            ui.style_mut().spacing.button_padding.x = 4.0;
            ui::button(ui, "Check", Look::Primary, can_check)
        });
        if check.inner.clicked() {
            action = Some(Action::Check);
        }

        // Under the colors: the Possible number's switch, Give up and New game.
        let switch_row = Rect::from_min_size(pos2(frame.left(), y + PALETTE_HEIGHT + 14.0), vec2(frame.width(), 40.0));
        let actions_row = switch_row.translate(vec2(0.0, 52.0));
        let show = self.show_possible;
        ui.scope_builder(UiBuilder::new().max_rect(switch_row).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.label(RichText::new("Possible codes").font(ui::regular(16.0)).color(theme::MUTED));
            ui.add_space(4.0);
            for (choice, label) in [(false, "Hide"), (true, "Show")] {
                let look = if choice == show { Look::Selected } else { Look::Plain };
                if ui::button(ui, label, look, true).clicked() {
                    action = Some(Action::ShowPossible(choice));
                }
            }
        });
        ui.scope_builder(UiBuilder::new().max_rect(actions_row).layout(Layout::left_to_right(Align::Center)), |ui| {
            if ui::button(ui, "Give up", Look::Plain, playing).clicked() {
                action = Some(Action::GiveUp);
            }
            if ui::button(ui, "New game", Look::Plain, true).clicked() {
                action = Some(Action::NewGame);
            }
        });

        // The end of the game.
        if self.result_shows() {
            let history = self.state.history.len();
            let clicked = if self.state.status == Status::Won {
                let badge = self.state.is_record.then_some("New best");
                ui::result_panel(ui, board, "Code cracked!", &["You found it in".to_owned()], Some(guesses(history)), badge, "New game")
            } else {
                let title = if self.state.status == Status::Lost { "Out of guesses" } else { "You gave up" };
                let lines = ["The code was".to_owned()];
                // The pegs go where a score would.
                let drawing = Some(vec2(3.0 * 42.0 + 36.0, 36.0));
                let shown = ui::result_panel_with(ui, board, &ui::Panel { title, lines: &lines, drawing, buttons: &["New game"], ..ui::Panel::default() });
                for index in 0..CODE_LENGTH {
                    let center = shown.drawing.center() + vec2((index as f32 - 1.5) * 42.0, 0.0);
                    draw_peg(ui.painter(), self.state.code.get(index).copied(), center, 36.0, vec2(1.0, 1.0), 1.0);
                }
                shown.clicked.is_some()
            };
            if clicked {
                action = Some(Action::NewGame);
            }
        }

        match action {
            Some(Action::Add(color)) => self.add(color),
            Some(Action::Remove) => self.remove(),
            Some(Action::Check) => self.check(),
            Some(Action::GiveUp) => self.give_up(),
            Some(Action::NewGame) => self.new_game(),
            Some(Action::ShowPossible(show)) => self.choose_show_possible(show),
            None => {}
        }
        if moving {
            ui.ctx().request_repaint();
        } else if self.is_playing() {
            // The ring around the next hole pulses.
            ui.ctx().request_repaint_after(Duration::from_millis(50));
        }
    }
}

