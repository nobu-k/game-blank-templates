//! Memory on the screen: the cards, the numbers, the buttons and the animations.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::f32::consts::PI;

use kit::egui::{Align, Align2, Color32, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, RichText, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{Card, GameState, MISS_PAUSE, Move, PAIR_PAUSE, SIZES, Status};
use crate::{Rules, pictures, state};

const DEFAULT_SIZE: usize = 4;

/// The card colors of the web version.
pub const CARD_WHITE: Color32 = Color32::from_rgb(242, 245, 247);
pub const CARD_BACK: Color32 = Color32::from_rgb(42, 93, 148);
/// A found card's face: mostly the board's color, so the cards still in play stand out.
const FOUND_FACE: Color32 = Color32::from_rgb(56, 69, 79);

const FLIP_SECONDS: f32 = 0.42;
const LIFT_SECONDS: f32 = 0.12;
const DIM_SECONDS: f32 = 0.3;
/// Two cards that match rise a little once they are face up.
const PAIR_RISE_AFTER: f32 = 0.36;

const ARROWS: [(Key, Move); 4] = [
    (Key::ArrowLeft, Move { col: -1, row: 0 }),
    (Key::ArrowRight, Move { col: 1, row: 0 }),
    (Key::ArrowUp, Move { col: 0, row: -1 }),
    (Key::ArrowDown, Move { col: 0, row: 1 }),
];

/// Something a button asks for, done once the frame is drawn.
type Action = Box<dyn FnOnce(&mut App)>;

fn best_key(size: usize) -> String {
    format!("memory.best.{size}")
}

/// Moves value toward target by step at most.
fn approach(value: &mut f32, target: f32, step: f32) {
    *value = if *value < target { (*value + step).min(target) } else { (*value - step).max(target) };
}

/// What the cards that are face up right now mean.
fn describe_turn(face_up: &[Card], is_pair: bool) -> String {
    let capitalize = |text: String| {
        let mut chars = text.chars();
        chars.next().map(|first| first.to_uppercase().chain(chars).collect::<String>()).unwrap_or_default()
    };
    match face_up {
        [] => "Turn over two cards to find a pair.".into(),
        [only] => format!("{}. Where is the other one?", capitalize(pictures::name_of(only.picture))),
        [first, second, ..] => format!(
            "{} and {}: {}",
            capitalize(pictures::name_of(first.picture)),
            pictures::name_of(second.picture),
            if is_pair { "a pair!" } else { "not a pair." }
        ),
    }
}

/// A rounded card with a slightly darker edge along the bottom.
fn card_shape(painter: &Painter, rect: Rect, radius: f32, color: Color32, edge: f32) {
    painter.rect_filled(rect, radius, theme::mix(color, Color32::BLACK, edge));
    painter.rect_filled(Rect::from_min_max(rect.min, pos2(rect.max.x, rect.max.y - 2.0)), radius, color);
}

/// Every card has the same back: a diamond lattice inside a thin frame.
fn draw_back(painter: &Painter, rect: Rect, radius: f32, bright: bool) {
    // Under the mouse the back gets 18% brighter, as on the web.
    let brighter = |channel: u8| (channel as f32 * 1.18).round().min(255.0) as u8;
    let base = if bright { Color32::from_rgb(brighter(CARD_BACK.r()), brighter(CARD_BACK.g()), brighter(CARD_BACK.b())) } else { CARD_BACK };
    card_shape(painter, rect, radius, base, 0.22);
    let lattice = painter.with_clip_rect(rect.shrink(rect.width().min(rect.height()) * 0.035));
    let tile = rect.size() / 4.0;
    let line = Stroke::new(tile.x.min(tile.y) * 0.17, Color32::from_white_alpha(33));
    for k in -4..=4 {
        let x = rect.left() + k as f32 * tile.x;
        lattice.line_segment([pos2(x, rect.top()), pos2(x + rect.width(), rect.bottom())], line);
        lattice.line_segment([pos2(x, rect.bottom()), pos2(x + rect.width(), rect.top())], line);
    }
    let frame = rect.shrink2(rect.size() * 0.09);
    ui::outline(painter, frame, (frame.width().min(frame.height()) * 0.08).min(radius), 1.5, Color32::from_white_alpha(82));
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The card the keyboard is on, once a card was clicked or an arrow key pressed.
    cursor: Option<usize>,
    /// Whether to show where the cursor is: after an arrow key, until the next click.
    keyboard: bool,
    hovered: Option<usize>,
    /// How long the two face-up cards have been up.
    waited: f32,
    over_for: f32,
    /// Per card: how far it has turned over, risen under the mouse, and gone dark.
    turned: Vec<f32>,
    lifted: Vec<f32>,
    dimmed: Vec<f32>,
    board_rect: Rect,
    card_rects: Vec<Rect>,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best = SIZES
            .iter()
            .filter_map(|&size| storage::get(&best_key(size)).filter(|turns| *turns > 0).map(|turns| (size, turns as u32)))
            .collect();
        let cards = state::deal(&rules, DEFAULT_SIZE, &mut random);
        App {
            rules,
            random,
            state: state::start_game(DEFAULT_SIZE, cards, best),
            cursor: None,
            keyboard: false,
            hovered: None,
            waited: 0.0,
            over_for: 0.0,
            turned: Vec::new(),
            lifted: Vec::new(),
            dimmed: Vec::new(),
            board_rect: Rect::NOTHING,
            card_rects: Vec::new(),
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// The middle of a card on the screen, as drawn last time.
    pub fn card_center(&self, index: usize) -> Pos2 {
        self.card_rects.get(index).map_or(Pos2::ZERO, |rect| rect.center())
    }

    pub fn new_game(&mut self, size: usize) {
        self.state = state::new_game(&self.rules, &self.state, size, &mut self.random);
        self.cursor = None;
        self.keyboard = false;
        self.waited = 0.0;
        self.over_for = 0.0;
        self.turned.clear();
        self.lifted.clear();
        self.dimmed.clear();
    }

    pub fn flip(&mut self, index: usize) {
        let flips = self.state.flips;
        self.state = state::flip(&self.rules, &self.state, index);
        if self.state.flips != flips {
            self.waited = 0.0;
        }
    }

    fn end_turn(&mut self) {
        let before = self.state.best.clone();
        self.state = state::end_turn(&self.rules, &self.state);
        if self.state.best != before {
            for (size, turns) in &self.state.best {
                storage::set(&best_key(*size), i64::from(*turns));
            }
        }
    }

    fn face_up(&self) -> Vec<Card> {
        state::face_up_cards(&self.state.cards)
    }

    fn is_pair(&self) -> bool {
        let face_up = self.face_up();
        face_up.len() >= 2 && (self.rules.is_match)(face_up[0], face_up[1])
    }

    fn is_over(&self) -> bool {
        (self.rules.is_won)(&self.state.cards)
    }

    fn card_at(&self, pos: Pos2) -> Option<usize> {
        self.card_rects.iter().take(self.state.cards.len()).position(|rect| rect.contains(pos))
    }

    /// Where each card is heading: turned over, risen under the mouse, gone dark.
    fn targets(&self) -> Vec<(f32, f32, f32)> {
        let cards = &self.state.cards;
        let hovered = self.hovered.filter(|&index| index < cards.len() && (self.rules.can_flip)(cards, index));
        cards
            .iter()
            .enumerate()
            .map(|(index, card)| {
                let turned = if card.status == Status::Down { 0.0 } else { 1.0 };
                let lifted = if hovered == Some(index) { 1.0 } else { 0.0 };
                let dimmed = if card.status == Status::Found { 1.0 } else { 0.0 };
                (turned, lifted, dimmed)
            })
            .collect()
    }

    /// The app's part of a turn, and the animations.
    fn animate(&mut self, seconds: f32) {
        // Leave both cards up for a moment, then end the turn.
        if self.face_up().len() >= 2 {
            self.waited += seconds;
            if self.waited >= if self.is_pair() { PAIR_PAUSE } else { MISS_PAUSE } {
                self.waited = 0.0;
                self.end_turn();
            }
        } else {
            self.waited = 0.0;
        }
        let targets = self.targets();
        self.turned.resize(targets.len(), 0.0);
        self.lifted.resize(targets.len(), 0.0);
        self.dimmed.resize(targets.len(), 0.0);
        for (index, (turned, lifted, dimmed)) in targets.into_iter().enumerate() {
            approach(&mut self.turned[index], turned, seconds / FLIP_SECONDS);
            approach(&mut self.lifted[index], lifted, seconds / LIFT_SECONDS);
            approach(&mut self.dimmed[index], dimmed, seconds / DIM_SECONDS);
        }
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };
    }

    /// Whether anything still moves or waits, so the window has to keep drawing.
    fn is_busy(&self) -> bool {
        let targets = self.targets();
        self.face_up().len() >= 2
            || (self.is_over() && self.over_for <= 0.5)
            || targets.len() != self.turned.len()
            || targets.iter().enumerate().any(|(index, &(turned, lifted, dimmed))| {
                self.turned[index] != turned || self.lifted[index] != lifted || self.dimmed[index] != dimmed
            })
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, direction) in ARROWS {
            if pressed(key) {
                self.cursor = match self.cursor {
                    None => Some(0),
                    Some(cursor) => {
                        let next = (self.rules.move_cursor)(cursor, direction, self.state.size);
                        Some(if next < self.state.cards.len() { next } else { cursor })
                    }
                };
                self.keyboard = true;
            }
        }
        if (pressed(Key::Enter) || pressed(Key::Space))
            && let Some(cursor) = self.cursor
        {
            self.keyboard = true;
            self.flip(cursor);
        }
    }

    fn draw_card(&self, painter: &Painter, index: usize, card: Card, rect: Rect, pair: bool) {
        let turned = theme::ease_out_cubic(self.turned.get(index).copied().unwrap_or(0.0));
        let lift = 3.0 * theme::ease_out_cubic(self.lifted.get(index).copied().unwrap_or(0.0));
        let grow = if pair { 1.0 + 0.05 * ((self.waited - PAIR_RISE_AFTER) / 0.2).clamp(0.0, 1.0) } else { 1.0 };
        // Turning over: the card gets narrower until it shows its edge, then wider again.
        let squeeze = (PI * turned).cos().abs();
        let shown = Rect::from_center_size(rect.center() - vec2(0.0, lift), vec2(rect.width() * grow * squeeze, rect.height() * grow));
        let radius = (rect.width() * 0.12).min(shown.width() / 2.0);
        if turned < 0.5 {
            draw_back(painter, shown, radius, lift > 0.0);
            return;
        }
        let dim = theme::ease_out_cubic(self.dimmed.get(index).copied().unwrap_or(0.0));
        let face = theme::mix(CARD_WHITE, FOUND_FACE, dim);
        card_shape(painter, shown, radius, face, 0.12 * (1.0 - dim));
        if pair {
            let ink = theme::PIECES[pictures::picture_of(card.picture).color].1;
            ui::outline(painter, shown, radius, 4.0, ink);
        }
        pictures::draw(painter, card.picture, shown);
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.animate(seconds);
        self.handle_keys(ui);

        // Sizes: the board gets whatever room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let side = (area.width() - 20.0).min(area.height() - 66.0 - 24.0 - 100.0).clamp(120.0, 652.0).floor();
        let column = Rect::from_min_size(pos2(area.center().x - side / 2.0 - 10.0, area.top()), vec2(side + 20.0, area.height()));

        let size = self.state.size;
        let pair_count = self.state.cards.len() / 2;
        let turns = (self.rules.turns_taken)(self.state.flips);
        let best = self.state.best.get(&size).copied();
        let stats = [
            ("Turns", turns.to_string()),
            ("Pairs", format!("{}/{pair_count}", (self.rules.pairs_found)(&self.state.cards))),
            ("Best", best.map_or("–".to_owned(), |best| best.to_string())),
        ];
        let top = ui::header(ui, column, "Memory", &stats);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), vec2(side, side));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);

        let gap = if side >= 400.0 { 10.0 } else { (side * 0.025).round().max(4.0) };
        let card = (side - gap * (size as f32 - 1.0)) / size as f32;
        self.card_rects = (0..size * size)
            .map(|index| {
                let (col, row) = ((index % size) as f32, (index / size) as f32);
                Rect::from_min_size(board.min + vec2(col * (card + gap), row * (card + gap)), vec2(card, card))
            })
            .collect();

        // The mouse.
        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        self.hovered = response.hover_pos().and_then(|pos| self.card_at(pos));
        if let Some(index) = self.hovered
            && (self.rules.can_flip)(&self.state.cards, index)
        {
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        }
        if response.clicked()
            && let Some(index) = response.interact_pointer_pos().and_then(|pos| self.card_at(pos))
        {
            self.cursor = Some(index);
            self.keyboard = false;
            self.flip(index);
        }

        // The cards.
        let face_up = self.face_up();
        let is_pair = self.is_pair();
        let painter = ui.painter().with_clip_rect(board.expand(10.0));
        for (index, (each, rect)) in self.state.cards.iter().zip(&self.card_rects).enumerate() {
            self.draw_card(&painter, index, *each, *rect, each.status == Status::Up && is_pair);
        }
        if self.keyboard
            && let Some(rect) = self.cursor.and_then(|cursor| self.card_rects.get(cursor))
        {
            ui::outline(&painter, rect.expand(5.0), rect.width() * 0.12 + 5.0, 3.0, CARD_WHITE);
        }

        // The line under the board, and the controls.
        let is_over = self.is_over();
        let readout = if is_over {
            format!("All {} found in {}.", ui::count(pair_count, "pair"), ui::count(turns as usize, "turn"))
        } else {
            describe_turn(&face_up, is_pair)
        };
        ui.painter().text(pos2(column.left(), board.bottom() + 20.0), Align2::LEFT_TOP, readout, ui::regular(16.0), theme::MUTED);
        let row = Rect::from_min_size(pos2(column.left(), board.bottom() + 52.0), vec2(column.width(), 40.0));
        let mut action: Option<Action> = None;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            ui.label(RichText::new("Size").font(ui::regular(16.0)).color(theme::MUTED));
            ui.spacing_mut().item_spacing.x = 6.0;
            for each in SIZES {
                let look = if each == size { Look::Selected } else { Look::Plain };
                if ui::button(ui, &format!("{each} × {each}"), look, true).clicked() {
                    action = Some(Box::new(move |app: &mut App| app.new_game(each)));
                }
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::button(ui, "New game", Look::Plain, true).clicked() {
                    action = Some(Box::new(move |app: &mut App| app.new_game(size)));
                }
            });
        });

        // The end of the game.
        if is_over && self.over_for > 0.5 {
            let badge = self.state.is_record.then_some("New best");
            let lines = [format!("{size} × {size}, {}", ui::count(pair_count, "pair"))];
            if ui::result_panel(ui, board, "All pairs found!", &lines, Some(ui::count(turns as usize, "turn")), badge, "New game") {
                action = Some(Box::new(move |app: &mut App| app.new_game(size)));
            }
        }

        if let Some(action) = action {
            action(self);
        }
        if self.is_busy() {
            ui.ctx().request_repaint();
        }
    }
}
