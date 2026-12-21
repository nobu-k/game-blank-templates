//! Word Guess on the screen: the balloons, the word, the keys and the buttons.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::HashMap;
use std::time::Duration;

use kit::egui::{
    self, Align, Align2, Color32, Event, Key, Layout, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, WidgetInfo,
    WidgetType, pos2, vec2,
};
use kit::ui::{self, Look, Panel, Stat};
use kit::{Random, theme};

use crate::balloons::{self, BALLOONS};
use crate::model::{ALPHABET, BLANK, CHANCES, GameState, LetterState, News, Status};
use crate::{Rules, saved, state};

/// The game is drawn in a column this wide at most, as in the web version.
const WIDTH: f32 = 672.0;
/// The board inside its frame is this tall, or less in a small window.
const BOARD_HEIGHT: f32 = 248.0;
const SMALLEST_BOARD: f32 = 180.0;
/// Room under the board's frame for the readout, the keys and the buttons.
const BELOW_BOARD: f32 = 253.0;
/// The keys: rows of 9, 9 and 8, the last one centered, at most KEYS_WIDTH wide.
const KEYS_WIDTH: f32 = 544.0;
const KEY_HEIGHT: f32 = 46.0;
const KEY_GAP: f32 = 6.0;
/// Each tile is at most this wide, and 5/4 as tall.
const TILE_WIDTH: f32 = 48.0;
const TILE_GAP: f32 = 8.0;

// How long things take, in seconds.
const RESULT_DELAY: f32 = 0.5;
const LETTER_SECONDS: f32 = 0.26;
const MISS_SECONDS: f32 = 0.22;

/// The letter on a key that is in the word, dark on green.
const RIGHT_INK: Color32 = Color32::from_rgb(8, 36, 20);

fn balloons(amount: i32) -> String {
    if amount == 1 { "1 balloon".to_owned() } else { format!("{amount} balloons") }
}

/// The line under the board: what just happened, or what to do next.
fn readout(news: News, status: Status, word: &str, left: i32) -> String {
    match (status, news) {
        (Status::Won, _) => format!("You found {word} with {} left!", balloons(left)),
        (Status::Lost, _) => format!("Out of balloons. The word was {word}."),
        (_, News::Start) => "Guess the word, one letter at a time.".to_owned(),
        (_, News::Skipped) => "A new word, and your streak starts again.".to_owned(),
        (_, News::Right(letter)) => format!("Yes, {letter} is in the word!"),
        (_, News::Wrong(letter)) => format!("No {letter} in this word."),
        (_, News::Again(letter)) => format!("You tried {letter} already."),
    }
}

/// What the game passes to letter_for_key for a key: for a letter key, the
/// letter it types ("a", or "A" with Shift); for any other key, its name as
/// egui gives it, such as "7", "Enter" or "Space".
pub fn key_text(key: Key, shift: bool) -> String {
    let name = key.name();
    if name.len() == 1 && name.chars().all(|c| c.is_ascii_alphabetic()) && !shift { name.to_ascii_lowercase() } else { name.to_owned() }
}

/// An easing like CSS's cubic-bezier(x1, y1, x2, y2).
fn cubic_bezier(x1: f32, y1: f32, x2: f32, y2: f32, t: f32) -> f32 {
    let t = t.clamp(0.0, 1.0);
    let at = |u: f32, a: f32, b: f32| 3.0 * (1.0 - u) * (1.0 - u) * u * a + 3.0 * (1.0 - u) * u * u * b + u * u * u;
    let (mut low, mut high) = (0.0, 1.0);
    for _ in 0..24 {
        let u = (low + high) / 2.0;
        if at(u, x1, x2) < t {
            low = u;
        } else {
            high = u;
        }
    }
    at((low + high) / 2.0, y1, y2)
}

/// Letters pop into their tiles, a little too big at first.
fn letter_pop(t: f32) -> f32 {
    cubic_bezier(0.3, 0.0, 0.3, 1.4, t)
}

/// How a tile looks: a letter that was found, a blank, or a letter that
/// wasn't found, shown once the game is lost.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TileLook {
    Found,
    Blank,
    Revealed,
}

/// A line through text centered on center: how crossed out letters look.
fn strike(painter: &Painter, center: Pos2, width: f32, color: Color32) {
    painter.line_segment([center - vec2(width / 2.0, 0.0), center + vec2(width / 2.0, 0.0)], Stroke::new(2.0, color));
}

/// A tile with a lighter line along its bottom edge, like the web's inset shadow.
fn underlined_tile(painter: &Painter, rect: Rect, fill: Color32, line: Color32) {
    painter.rect_filled(rect, 8.0, line);
    painter.rect_filled(Rect::from_min_max(rect.min, rect.max - vec2(0.0, 3.0)), 8.0, fill);
}

enum Action {
    Guess(char),
    NewWord,
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// Seconds since the game opened, and when each letter, miss and pop appeared.
    clock: f32,
    letter_born: HashMap<(u32, usize, char, TileLook), f32>,
    miss_born: HashMap<(u32, usize, char), f32>,
    popped_at: HashMap<(u32, usize), f32>,
    over_for: f32,
    board_rect: Rect,
    key_rects: Vec<Rect>,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let entry = state::new_entry(&rules, random.next_f64());
        App {
            rules,
            random,
            state: state::start_game(entry, saved::load_streak(), 0, News::Start),
            clock: 0.0,
            letter_born: HashMap::new(),
            miss_born: HashMap::new(),
            popped_at: HashMap::new(),
            over_for: 0.0,
            board_rect: Rect::NOTHING,
            key_rects: Vec::new(),
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// For tests: start from a word that is known.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// Where the key for a letter was drawn last time.
    pub fn key_rect(&self, letter: char) -> Rect {
        ALPHABET.find(letter).and_then(|index| self.key_rects.get(index)).copied().unwrap_or(Rect::NOTHING)
    }

    fn is_playing(&self) -> bool {
        self.state.status == Status::Playing
    }

    pub fn result_shows(&self) -> bool {
        !self.is_playing() && self.over_for > RESULT_DELAY
    }

    fn change(&mut self, state: GameState) {
        if state.streak != self.state.streak {
            saved::save_streak(state.streak);
        }
        self.state = state;
    }

    pub fn guess(&mut self, letter: char) {
        self.change(state::guess(&self.rules, &self.state, letter));
    }

    pub fn press(&mut self, key: &str) {
        self.change(state::press_key(&self.rules, &self.state, key));
    }

    pub fn new_game(&mut self) {
        let random = self.random.next_f64();
        self.change(state::new_game(&self.rules, &self.state, random));
    }

    /// Balloons left, from 0 to CHANCES.
    pub fn left(&self) -> i32 {
        (self.rules.misses_left)(self.state.entry.word, &self.state.guessed, CHANCES).clamp(0, CHANCES)
    }

    /// What each tile shows, and how.
    pub fn tiles(&self) -> Vec<(Option<char>, TileLook)> {
        let word = self.state.entry.word;
        let lost = self.state.status == Status::Lost;
        (self.rules.masked_word)(word, &self.state.guessed)
            .chars()
            .enumerate()
            .map(|(index, letter)| match letter {
                BLANK if lost => (word.chars().nth(index), TileLook::Revealed),
                BLANK => (None, TileLook::Blank),
                letter => (Some(letter), TileLook::Found),
            })
            .collect()
    }

    pub fn misses(&self) -> Vec<char> {
        let word = self.state.entry.word;
        self.state.guessed.iter().copied().filter(|letter| (self.rules.is_miss)(word, *letter)).collect()
    }

    pub fn readout_text(&self) -> String {
        readout(self.state.news, self.state.status, self.state.entry.word, self.left())
    }

    /// Typed letters guess, and once the game is over, Enter starts the next word.
    fn handle_keys(&mut self, ui: &Ui) {
        let presses: Vec<(Key, egui::Modifiers)> = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key { key, pressed: true, repeat: false, modifiers, .. }
                        if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
                    {
                        Some((*key, *modifiers))
                    }
                    _ => None,
                })
                .collect()
        });
        for (key, modifiers) in presses {
            // So that a button with the focus doesn't take them too.
            if matches!(key, Key::Enter | Key::Space) || key.name().len() == 1 {
                ui.input_mut(|input| input.consume_key(modifiers, key));
            }
            if key == Key::Enter && !self.is_playing() {
                self.new_game();
            } else {
                self.press(&key_text(key, modifiers.shift));
            }
        }
    }

    /// Notes when letters, misses and pops appear. Returns whether anything is still moving.
    fn animate(&mut self, seconds: f32) -> bool {
        self.clock += seconds;
        let round = self.state.round;
        let clock = self.clock;
        let mut letters = HashMap::new();
        for (index, (letter, look)) in self.tiles().into_iter().enumerate() {
            if let Some(letter) = letter {
                let key = (round, index, letter, look);
                letters.insert(key, self.letter_born.get(&key).copied().unwrap_or(clock));
            }
        }
        self.letter_born = letters;
        let misses: HashMap<_, _> = self
            .misses()
            .into_iter()
            .enumerate()
            .map(|(index, letter)| {
                let key = (round, index, letter);
                (key, self.miss_born.get(&key).copied().unwrap_or(clock))
            })
            .collect();
        self.miss_born = misses;
        let wrong = CHANCES - self.left();
        let popped: HashMap<_, _> = (0..BALLOONS.len())
            .filter(|&index| wrong >= BALLOONS[index].pops_at)
            .map(|index| ((round, index), self.popped_at.get(&(round, index)).copied().unwrap_or(clock)))
            .collect();
        self.popped_at = popped;
        self.over_for = if self.is_playing() { 0.0 } else { self.over_for + seconds };

        let young = |born: &f32, seconds: f32| clock - born < seconds;
        self.letter_born.values().any(|born| young(born, LETTER_SECONDS))
            || self.miss_born.values().any(|born| young(born, MISS_SECONDS))
            || self.popped_at.values().any(|born| young(born, balloons::SPARK_SECONDS))
            || (!self.is_playing() && self.over_for < RESULT_DELAY + 0.1)
    }

    /// The balloons on the left; the clue, the word and the misses beside them.
    fn draw_board(&self, painter: &Painter, board: Rect, left: i32) {
        let content = board.shrink2(vec2(20.0, 8.0));
        let picture_width = (content.width() * 0.34).round().clamp(112.0, 208.0);
        // The balloons may use the board's whole height.
        let picture = Rect::from_min_size(pos2(content.left(), board.top()), vec2(picture_width, board.height()));
        let text = Rect::from_min_max(pos2(picture.right() + 24.0, content.top()), content.max);
        let round = self.state.round;
        let ages = |index: usize| self.popped_at.get(&(round, index)).map_or(f32::INFINITY, |born| self.clock - born);
        balloons::draw_bunch(painter, picture, CHANCES - left, self.state.status == Status::Won, self.clock, ages);

        let tiles = self.tiles();
        let count = tiles.len() as f32;
        let width = if tiles.is_empty() { TILE_WIDTH } else { TILE_WIDTH.min((text.width() - TILE_GAP * (count - 1.0)) / count) };
        let height = width * 5.0 / 4.0;
        let size = (text.width() / count.max(4.0) * 0.6).min(32.0).round();
        let word_top = (text.center().y - height / 2.0).round();
        let row_left = text.center().x - (count * width + (count - 1.0) * TILE_GAP) / 2.0;
        let board_white = |t: f32| theme::mix(theme::BOARD, theme::WHITE, t);
        let blank = theme::mix(theme::BOARD, Color32::BLACK, 0.25);
        for (index, (letter, look)) in tiles.into_iter().enumerate() {
            let tile = Rect::from_min_size(pos2(row_left + index as f32 * (width + TILE_GAP), word_top), vec2(width, height));
            match look {
                TileLook::Found => underlined_tile(painter, tile, board_white(0.12), theme::mix(board_white(0.12), theme::WHITE, 0.55)),
                TileLook::Blank => underlined_tile(painter, tile, blank, theme::mix(blank, theme::WHITE, 0.3)),
                TileLook::Revealed => ui::dashed_rect(painter, tile.shrink(1.0), 7.0, Stroke::new(2.0, board_white(0.35)), 4.0, 3.0),
            }
            if let Some(letter) = letter {
                let born = self.letter_born.get(&(round, index, letter, look)).copied().unwrap_or(f32::NEG_INFINITY);
                let t = letter_pop((self.clock - born) / LETTER_SECONDS);
                let grow = 0.3 + 0.7 * t;
                let color = if look == TileLook::Revealed { theme::YELLOW } else { theme::WHITE };
                let font = ui::bold(((size * grow) * 2.0).round().max(1.0) / 2.0);
                painter.text(tile.center() - vec2(0.0, 1.0), Align2::CENTER_CENTER, letter, font, color.gamma_multiply(t.min(1.0)));
            }
        }

        self.draw_clue(painter, text, word_top - 12.0);
        self.draw_misses(painter, text, word_top + height + 12.0);
    }

    fn draw_clue(&self, painter: &Painter, text: Rect, bottom: f32) {
        let category = self.state.entry.category;
        let width = |text: &str| painter.layout_no_wrap(text.to_owned(), ui::bold(16.0), Color32::WHITE).size().x;
        let label_width = width("Clue:");
        let pill_width = width(category) + 24.0;
        let x = text.center().x - (label_width + 6.0 + pill_width) / 2.0;
        let pill = Rect::from_min_size(pos2(x + label_width + 6.0, bottom - 26.0), vec2(pill_width, 26.0));
        let label = theme::mix(theme::BOARD, theme::WHITE, 0.65);
        painter.text(pos2(x, pill.center().y), Align2::LEFT_CENTER, "Clue:", ui::bold(16.0), label);
        painter.rect_filled(pill, 13.0, theme::YELLOW);
        painter.text(pill.center(), Align2::CENTER_CENTER, category, ui::bold(16.0), theme::BOARD);
    }

    /// "Not in the word:" and the wrong letters, crossed out, in lines as wide as text.
    fn draw_misses(&self, painter: &Painter, text: Rect, top: f32) {
        const CHIP: f32 = 26.0;
        let painter = painter.with_clip_rect(self.board_rect);
        let width = |text: &str| painter.layout_no_wrap(text.to_owned(), ui::regular(15.0), Color32::WHITE).size().x;
        let misses = self.misses();
        // Each item: its width, and what it is: the label, "none yet", or the index of a miss.
        let mut items = vec![(width("Not in the word:"), None)];
        if misses.is_empty() {
            items.push((width("none yet"), Some(usize::MAX)));
        } else {
            items.extend((0..misses.len()).map(|index| (CHIP, Some(index))));
        }
        let mut lines: Vec<Vec<(f32, Option<usize>)>> = vec![Vec::new()];
        let mut used = 0.0;
        for item in items {
            let line = lines.last_mut().expect("there is a line");
            let needed = if line.is_empty() { item.0 } else { used + 6.0 + item.0 };
            if !line.is_empty() && needed > text.width() {
                lines.push(vec![item]);
                used = item.0;
            } else {
                line.push(item);
                used = needed;
            }
        }
        let label = theme::mix(theme::BOARD, theme::WHITE, 0.65);
        let mut y = top;
        for line in lines {
            let total: f32 = line.iter().map(|item| item.0).sum::<f32>() + 6.0 * (line.len() as f32 - 1.0);
            let mut x = text.center().x - total / 2.0;
            let middle = y + 14.0;
            for (item_width, item) in line {
                match item {
                    None => {
                        painter.text(pos2(x, middle), Align2::LEFT_CENTER, "Not in the word:", ui::regular(15.0), label);
                    }
                    Some(usize::MAX) => {
                        let faint = theme::mix(theme::BOARD, theme::WHITE, 0.4);
                        painter.text(pos2(x, middle), Align2::LEFT_CENTER, "none yet", ui::regular(15.0), faint);
                    }
                    Some(index) => self.draw_miss(&painter, pos2(x + CHIP / 2.0, middle), misses[index], index),
                }
                x += item_width + 6.0;
            }
            y += 28.0 + 6.0;
        }
    }

    fn draw_miss(&self, painter: &Painter, center: Pos2, letter: char, index: usize) {
        let born = self.miss_born.get(&(self.state.round, index, letter)).copied().unwrap_or(f32::NEG_INFINITY);
        let t = theme::ease_out((self.clock - born) / MISS_SECONDS);
        let grow = 0.3 + 0.7 * t;
        let chip = Rect::from_center_size(center, vec2(26.0, 26.0) * grow);
        painter.rect_filled(chip, 6.0 * grow, theme::mix(theme::BOARD, theme::mix(theme::BOARD, theme::WHITE, 0.1), t));
        let font = ui::bold(((15.0 * grow) * 2.0).round().max(1.0) / 2.0);
        let text = painter.text(center, Align2::CENTER_CENTER, letter, font, theme::WHITE.gamma_multiply(t));
        strike(painter, center + vec2(0.0, 1.0), text.width() + 2.0, theme::RED.gamma_multiply(t));
    }

    /// A key for every letter. Typing the letters does the same. Returns the letter clicked.
    fn draw_keys(&mut self, ui: &mut Ui, column: Rect, top: f32) -> Option<char> {
        let width = column.width().min(KEYS_WIDTH);
        let unit = (width - 17.0 * KEY_GAP) / 18.0;
        let left = column.center().x - width / 2.0;
        let playing = self.is_playing();
        let mut clicked = None;
        self.key_rects.clear();
        for (index, letter) in ALPHABET.chars().enumerate() {
            let row = (index / 9).min(2);
            let place = (index - row * 9) * 2 + usize::from(row == 2);
            let rect = Rect::from_min_size(
                pos2(left + place as f32 * (unit + KEY_GAP), top + row as f32 * (KEY_HEIGHT + KEY_GAP)),
                vec2(2.0 * unit + KEY_GAP, KEY_HEIGHT),
            );
            self.key_rects.push(rect);
            let look = (self.rules.letter_state)(self.state.entry.word, &self.state.guessed, letter);
            let used = look != LetterState::Unused;
            if key_button(ui, rect, letter, look, playing && !used) {
                clicked = Some(letter);
            }
        }
        clicked
    }

    /// The panel over the board at the end: the word, and after a win, the streak.
    /// Returns whether Next word was clicked.
    fn result_panel(&self, ui: &mut Ui, over: Rect) -> bool {
        let won = self.state.status == Status::Won;
        let painter = ui.painter().clone();
        let size = |text: &str, font| painter.layout_no_wrap(text.to_owned(), font, Color32::WHITE).size();
        // The word in big letters, a little apart, as in the web version.
        let spacing = 2.8;
        let letters: Vec<(String, f32)> =
            self.state.entry.word.chars().map(|letter| (letter.to_string(), size(&letter.to_string(), ui::bold(28.0)).x)).collect();
        let word_width = letters.iter().map(|letter| letter.1).sum::<f32>() + spacing * (letters.len() as f32 - 1.0).max(0.0);
        let word_height = size("W", ui::bold(28.0)).y;
        let streak = format!("Streak: {}", self.state.streak.current);
        let badge = (won && self.state.is_record).then_some("New best");
        let badge_width = badge.map_or(0.0, |badge| size(badge, ui::bold(13.0)).x + 18.0);
        let streak_width = size(&streak, ui::regular(16.0)).x + if badge.is_some() { 10.0 + badge_width } else { 0.0 };
        const STREAK_ROW: f32 = 4.0 + 26.0;

        let drawing = if won { vec2(word_width.max(streak_width), word_height + STREAK_ROW) } else { vec2(word_width, word_height) };
        let lines = if won { Vec::new() } else { vec!["The word was".to_owned()] };
        let panel = Panel {
            title: if won { "You got it!" } else { "Out of balloons" },
            lines: &lines,
            drawing: Some(drawing),
            buttons: &["Next word"],
            ..Panel::default()
        };
        let shown = ui::result_panel_with(ui, over, &panel);
        let area = shown.drawing;
        let mut x = area.center().x - word_width / 2.0;
        for (letter, letter_width) in letters {
            painter.text(pos2(x, area.top()), Align2::LEFT_TOP, letter, ui::bold(28.0), theme::TEXT);
            x += letter_width + spacing;
        }
        if won {
            let middle = area.top() + word_height + 4.0 + 13.0;
            let left = area.center().x - streak_width / 2.0;
            let end = painter.text(pos2(left, middle), Align2::LEFT_CENTER, &streak, ui::regular(16.0), theme::MUTED).right();
            if let Some(badge) = badge {
                let pill = Rect::from_min_size(pos2(end + 10.0, middle - 12.0), vec2(badge_width, 24.0));
                painter.rect_filled(pill, 12.0, theme::YELLOW);
                painter.text(pill.center(), Align2::CENTER_CENTER, badge, ui::bold(13.0), Color32::from_rgb(74, 50, 0));
            }
        }
        shown.clicked == Some(0)
    }
}

/// One of the keys under the board. Returns whether it was clicked.
fn key_button(ui: &mut Ui, rect: Rect, letter: char, look: LetterState, enabled: bool) -> bool {
    let response = ui.interact(rect, ui.id().with(("key", letter)), if enabled { Sense::click() } else { Sense::hover() });
    let label = match look {
        LetterState::Right => format!("{letter}, in the word"),
        LetterState::Wrong => format!("{letter}, not in the word"),
        LetterState::Unused => letter.to_string(),
    };
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &label));
    let painter = ui.painter();
    let font = ui::bold(20.0);
    match look {
        LetterState::Right => {
            painter.rect_filled(rect, 10.0, theme::GREEN);
            painter.text(rect.center(), Align2::CENTER_CENTER, letter, font, RIGHT_INK);
        }
        LetterState::Wrong => {
            ui::dashed_rect(painter, rect.shrink(0.5), 10.0, Stroke::new(1.0, theme::CONTROL_EDGE), 4.0, 3.0);
            let text = painter.text(rect.center(), Align2::CENTER_CENTER, letter, font, theme::MUTED);
            strike(painter, rect.center() + vec2(0.0, 1.0), text.width() + 4.0, theme::MUTED);
        }
        LetterState::Unused if !enabled => {
            // Faded, like a disabled button: 45% over the page.
            let background = theme::mix(theme::PAGE, theme::CONTROL, 0.45);
            painter.rect_filled(rect, 10.0, background);
            painter.rect_stroke(rect, 10.0, Stroke::new(1.0, theme::mix(theme::PAGE, theme::CONTROL_EDGE, 0.45)), StrokeKind::Inside);
            painter.text(rect.center(), Align2::CENTER_CENTER, letter, font, theme::mix(background, theme::TEXT, 0.45));
        }
        LetterState::Unused => {
            let pressed = response.is_pointer_button_down_on();
            let edge = if response.hovered() { theme::ACCENT } else { theme::CONTROL_EDGE };
            painter.rect_filled(rect, 10.0, if pressed { theme::PAGE } else { theme::CONTROL });
            painter.rect_stroke(rect, 10.0, Stroke::new(1.0, edge), StrokeKind::Inside);
            painter.text(rect.center() + vec2(0.0, if pressed { 1.0 } else { 0.0 }), Align2::CENTER_CENTER, letter, font, theme::TEXT);
        }
    }
    enabled && response.clicked()
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        let moving = self.animate(seconds);

        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let width = area.width().min(WIDTH);
        let column = Rect::from_min_size(pos2(area.center().x - width / 2.0, area.top()), vec2(width, area.height()));
        let left = self.left();
        let streak = self.state.streak;
        let stats = [
            Stat::new("Balloons", left.to_string()).suffix(format!("/{CHANCES}")),
            Stat::new("Streak", streak.current.to_string()),
            Stat::new("Best", streak.best.to_string()),
        ];
        let top = ui::header_stats(ui, column, "Word Guess", &stats);

        let height = (area.bottom() - BELOW_BOARD - 10.0 - (top + 24.0)).clamp(SMALLEST_BOARD, BOARD_HEIGHT);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), vec2(width - 20.0, height));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);
        let frame = board.expand(10.0);
        self.draw_board(ui.painter(), board, left);
        let readout = self.readout_text();
        ui.painter().text(pos2(frame.left(), frame.bottom() + 12.0), Align2::LEFT_TOP, readout, ui::regular(16.0), theme::MUTED);

        let mut action = None;
        let keys_top = frame.bottom() + 49.0;
        if let Some(letter) = self.draw_keys(ui, column, keys_top) {
            action = Some(Action::Guess(letter));
        }
        let controls = Rect::from_min_size(pos2(column.left(), keys_top + 3.0 * KEY_HEIGHT + 2.0 * KEY_GAP + 14.0), vec2(width, 40.0));
        let tip = pos2(column.left(), controls.center().y);
        ui.painter().text(tip, Align2::LEFT_CENTER, "You can type the letters, too.", ui::regular(15.0), theme::MUTED);
        ui.scope_builder(UiBuilder::new().max_rect(controls).layout(Layout::right_to_left(Align::Center)), |ui| {
            if ui::button(ui, "New word", Look::Plain, true).clicked() {
                action = Some(Action::NewWord);
            }
        });

        if self.result_shows() && self.result_panel(ui, board) {
            action = Some(Action::NewWord);
        }

        match action {
            Some(Action::Guess(letter)) => self.guess(letter),
            Some(Action::NewWord) => self.new_game(),
            None => {}
        }
        if moving {
            ui.ctx().request_repaint();
        } else {
            // The balloons sway all the time.
            ui.ctx().request_repaint_after(Duration::from_millis(33));
        }
    }
}
