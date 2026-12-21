//! Twenty-One on the screen: the table, the cards, the numbers, the buttons and
//! the animations. Every rule comes from self.rules, so this runs on a learner's
//! functions too.

use std::collections::{HashMap, HashSet};

use kit::egui::{Align, Align2, Color32, Event, Key, Layout, Painter, Rect, Shape, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::cards::symbol;
use crate::model::{BETS, Card, DEAL_GAP, DEALER_PAUSE, GameState, Outcome, Phase};
use crate::{Rules, pictures, state};

const BEST_KEY: &str = "twentyone.best";

/// How long a card takes to fly from the deck to its place, in seconds.
const FLIGHT: f32 = 0.42;
/// How long the dealer's hidden card takes to turn over.
const TURN: f32 = 0.45;
/// The tags (Bust, Twenty-one) and the banner pop up after these waits.
const TAG_WAIT: f32 = 0.3;
const TAG_POP: f32 = 0.24;
const BANNER_WAIT: f32 = 0.65;
const BANNER_WAIT_NATURAL: f32 = 1.0;
const BANNER_POP: f32 = 0.26;
/// The last round's banner stays in view this long before the result panel.
const RESULT_WAIT: f32 = 1.4;
/// The height of the space between the two hands.
const MIDDLE: f32 = 56.0;
/// The widest the game gets, as on the web.
const MAX_WIDTH: f32 = 928.0;

const LABEL: Color32 = Color32::from_rgb(195, 209, 219);
/// Text on the red, yellow and green pills.
const ON_RED: Color32 = Color32::from_rgb(61, 8, 5);
const ON_YELLOW: Color32 = Color32::from_rgb(74, 50, 0);
const ON_GREEN: Color32 = Color32::from_rgb(5, 48, 27);

fn felt_text() -> Color32 {
    theme::mix(theme::BOARD, theme::WHITE, 0.3)
}

fn total_fill() -> Color32 {
    theme::mix(theme::BOARD, theme::WHITE, 0.14)
}

fn deck_edge() -> Color32 {
    theme::mix(theme::BOARD, theme::WHITE, 0.2)
}

#[derive(Clone, Copy, PartialEq, Eq, Hash, Debug)]
enum Who {
    Dealer,
    Player,
}

/// How one card on the table moves.
struct CardLook {
    /// It waits this long at the deck before it flies, for the deal's order.
    delay: f32,
    /// Dealt face down: the dealer's hidden card.
    face_down: bool,
    /// Seconds since it appeared.
    age: f32,
    /// For a card dealt face down: how far it has turned face up, 0 to 1.
    shown: f32,
    /// Where it is in its hand, in points from the left. It glides when the hand closes up.
    x: Option<f32>,
}

/// Something a button asks for, done once the frame is drawn.
enum Action {
    PickBet(i32),
    Hit,
    Stand,
    Deal,
    NewGame,
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// Each card on the table by round, hand and place in the hand.
    looks: HashMap<(u32, Who, usize), CardLook>,
    dealer_wait: f32,
    /// Each hand's tag, and how long it has shown: dealer first.
    tags: [(Option<&'static str>, f32); 2],
    banner: Option<(u32, bool)>,
    banner_age: f32,
    over_for: f32,
    /// Whether something moves or waits, so the window has to keep drawing.
    busy: bool,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        Self::with_random(rules, Random::new())
    }

    /// The game with its own random numbers, so a test can know the cards.
    pub fn with_random(rules: Rules, random: Random) -> Self {
        let best = state::read_best(storage::get(BEST_KEY));
        App {
            rules,
            random,
            state: state::first_game(&rules, best),
            looks: HashMap::new(),
            dealer_wait: 0.0,
            tags: [(None, 0.0); 2],
            banner: None,
            banner_age: 0.0,
            over_for: 0.0,
            busy: false,
            board_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Where the table was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    // Actions

    fn change(&mut self, next: GameState) {
        if next.best != self.state.best {
            storage::set(BEST_KEY, i64::from(next.best));
        }
        self.state = next;
    }

    pub fn pick_bet(&mut self, bet: i32) {
        self.change(state::pick_bet(&self.state, bet));
    }

    pub fn deal(&mut self) {
        let random = &mut self.random;
        let next = state::deal(&self.rules, &self.state, &mut || random.next_f64());
        self.change(next);
    }

    pub fn hit(&mut self) {
        self.change(state::hit(&self.rules, &self.state));
    }

    pub fn stand(&mut self) {
        self.change(state::stand(&self.rules, &self.state));
    }

    pub fn new_game(&mut self) {
        self.change(state::new_game(&self.rules, &self.state));
    }

    fn act(&mut self, action: Action) {
        match action {
            Action::PickBet(bet) => self.pick_bet(bet),
            Action::Hit => self.hit(),
            Action::Stand => self.stand(),
            Action::Deal => self.deal(),
            Action::NewGame => self.new_game(),
        }
    }

    // What is going on

    fn is_over(&self) -> bool {
        state::is_over(&self.state)
    }

    fn hand(&self, who: Who) -> &[Card] {
        match who {
            Who::Dealer => &self.state.dealer,
            Who::Player => &self.state.player,
        }
    }

    /// The cards of a hand everybody can see.
    fn visible(&self, who: Who) -> &[Card] {
        match who {
            Who::Dealer => state::visible_dealer_cards(&self.state),
            Who::Player => &self.state.player,
        }
    }

    fn tag_of(&self, cards: &[Card]) -> Option<&'static str> {
        if (self.rules.is_bust)(cards) {
            Some("Bust")
        } else if (self.rules.is_natural)(cards) {
            Some("Twenty-one")
        } else {
            None
        }
    }

    /// A card as the line under the table says it, such as Q♥.
    fn short(&self, card: Option<&Card>) -> String {
        card.map_or("nothing".to_string(), |card| format!("{}{}", (self.rules.card_label)(*card), symbol(card.suit)))
    }

    /// What just happened, for the line under the table.
    fn describe(&self) -> String {
        let rules = &self.rules;
        let GameState { player, dealer, .. } = &self.state;
        match self.state.phase {
            Phase::Player => {
                let ask = "Hit (H) or stand (S)?";
                let you = (rules.hand_value)(player);
                if player.len() <= 2 {
                    let shows = (rules.hand_value)(&dealer[..dealer.len().min(1)]);
                    return format!("You have {you}, the dealer shows {shows}. {ask}");
                }
                return format!("You drew {}: {you}. {ask}", self.short(player.last()));
            }
            Phase::Dealer => {
                let total = (rules.hand_value)(dealer);
                if dealer.len() <= 2 {
                    return format!("The dealer turns over {}: {total}.", self.short(dealer.get(1)));
                }
                return format!("The dealer drew {}: {total}.", self.short(dealer.last()));
            }
            Phase::Ready => {}
        }
        let Some(result) = self.state.result else {
            return "Pick a bet, then press Enter to deal.".to_string();
        };
        let (you, them) = ((rules.hand_value)(player), (rules.hand_value)(dealer));
        let line = match result {
            Outcome::Natural => "Twenty-one with your first two cards!".to_string(),
            Outcome::Win if (rules.is_bust)(dealer) => format!("The dealer busts with {them}."),
            Outcome::Win => format!("You win, {you} against {them}."),
            Outcome::Push => format!("A push, {you} against {them}."),
            Outcome::Lose if (rules.is_bust)(player) => format!("Bust with {you}."),
            Outcome::Lose if (rules.is_natural)(dealer) => "The dealer has twenty-one.".to_string(),
            Outcome::Lose => format!("The dealer wins, {them} against {you}."),
        };
        let won = self.state.won;
        let chips = match won {
            1.. => format!(" +{won} chips."),
            ..0 => format!(" −{} chips.", -(won as i64)),
            0 => String::new(),
        };
        line + &chips
    }

    // Time

    fn animate(&mut self, seconds: f32) {
        // The dealer takes one card at a time, with a pause to watch each one.
        if self.state.phase == Phase::Dealer {
            self.dealer_wait += seconds;
            if self.dealer_wait >= DEALER_PAUSE {
                self.dealer_wait = 0.0;
                self.change(state::dealer_draws(&self.rules, &self.state));
            }
        } else {
            self.dealer_wait = 0.0;
        }

        let round = self.state.round;
        let mut alive = HashSet::new();
        let mut busy = self.state.phase == Phase::Dealer;
        for who in [Who::Dealer, Who::Player] {
            let shown = self.visible(who).len();
            for index in 0..self.hand(who).len() {
                let key = (round, who, index);
                alive.insert(key);
                let Some(look) = self.looks.get_mut(&key) else {
                    // The deal goes you, dealer, you, dealer: the first two cards of
                    // each hand wait their turn. Later cards come one at a time.
                    let order = index * 2 + usize::from(who == Who::Dealer);
                    let delay = if index < 2 { order as f32 * DEAL_GAP } else { 0.0 };
                    self.looks.insert(key, CardLook { delay, face_down: index >= shown, age: 0.0, shown: 0.0, x: None });
                    busy = true;
                    continue;
                };
                look.age += seconds;
                if look.face_down && index < shown {
                    look.shown = (look.shown + seconds / TURN).min(1.0);
                    busy |= look.shown < 1.0;
                }
                // Flying, then gliding into place when the hand closes up.
                busy |= look.age < look.delay + FLIGHT + 0.4;
            }
            let tag = self.tag_of(self.visible(who));
            let (before, age) = self.tags[who as usize];
            self.tags[who as usize] = (tag, if tag == before { age + seconds } else { 0.0 });
            busy |= tag.is_some() && age < TAG_WAIT + TAG_POP;
        }
        self.looks.retain(|key, _| alive.contains(key));

        // The banner shows once a round is over, and pops up after a wait.
        let banner = (round, self.state.result.is_some() && self.state.phase == Phase::Ready);
        if Some(banner) == self.banner {
            self.banner_age += seconds;
        } else {
            self.banner = Some(banner);
            self.banner_age = 0.0;
        }
        busy |= banner.1 && self.banner_age < BANNER_WAIT_NATURAL + BANNER_POP;
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };
        busy |= self.is_over() && self.over_for <= RESULT_WAIT;
        self.busy = busy;
    }

    // Input

    /// H hits, S stands, and Enter deals, or starts a new game once you're out
    /// of chips. Holding a key down doesn't repeat it.
    fn handle_keys(&mut self, ui: &Ui) {
        let mut keys = Vec::new();
        ui.input_mut(|input| {
            // Taken out, so that Enter doesn't also press a button that has the focus.
            input.events.retain(|event| match event {
                Event::Key { key: key @ (Key::H | Key::S | Key::Enter), pressed: true, repeat, modifiers, .. }
                    if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
                {
                    if !repeat {
                        keys.push(*key);
                    }
                    false
                }
                _ => true,
            });
        });
        for key in keys {
            match key {
                Key::H => self.hit(),
                Key::S => self.stand(),
                _ if self.is_over() => self.new_game(),
                _ => self.deal(),
            }
        }
    }

    // Drawing

    /// A hand's name, with its total and a tag when it's bust or a natural.
    fn draw_label(&self, painter: &Painter, name: &str, who: Who, x: f32, middle: f32, font: f32) {
        let galley = painter.layout_no_wrap(name.to_string(), ui::bold(font), LABEL);
        let right = x + galley.size().x;
        painter.galley(pos2(x, middle - galley.size().y / 2.0), galley, LABEL);
        let cards = self.visible(who);
        if cards.is_empty() {
            return;
        }
        let (total, right) = ui::pill(painter, &(self.rules.hand_value)(cards).to_string(), font, theme::WHITE, total_fill(), right + 6.0, middle, 0.5);
        painter.extend(total);
        let (tag, age) = self.tags[who as usize];
        if let Some(tag) = tag {
            let (color, fill) = if tag == "Bust" { (ON_RED, theme::RED) } else { (ON_YELLOW, theme::YELLOW) };
            let (shapes, end) = ui::pill(painter, tag, (font * 0.875).round(), color, fill, right + 6.0, middle, 0.5);
            ui::popped(painter, shapes, pos2((right + 6.0 + end) / 2.0, middle), (age - TAG_WAIT) / TAG_POP);
        }
    }

    /// The cards of a hand, overlapping more as it grows, so they always fit.
    #[allow(clippy::too_many_arguments)]
    fn draw_hand(&mut self, painter: &Painter, who: Who, left: f32, y: f32, width: f32, card: Vec2, deck: Rect, seconds: f32) {
        let cards = self.hand(who).to_vec();
        let step = (card.x * 1.1).min((width - card.x) / (cards.len().max(2) - 1) as f32);
        let ease = (seconds * 14.0).min(1.0);
        for (index, each) in cards.iter().enumerate() {
            let label = (self.rules.card_label)(*each);
            let Some(look) = self.looks.get_mut(&(self.state.round, who, index)) else { continue };
            let target = index as f32 * step;
            let x = look.x.map_or(target, |x| x + (target - x) * ease);
            look.x = Some(x);
            let place = pos2((left + x).round(), y.round());
            let flight = (look.age - look.delay) / FLIGHT;
            let along = if flight > 0.0 { theme::ease_out_cubic(flight) } else { 0.0 };
            let at = deck.min + (place - deck.min) * along;
            // How far it is turned away: 0 face up, 1 face down.
            let turned = if look.face_down { 1.0 - theme::ease_in_out(look.shown) } else { 1.0 - theme::ease_in_out(flight) };
            pictures::card(painter, each.rank, each.suit, &label, Rect::from_min_size(at, card), turned);
        }
    }

    /// The deck, a little stack in the corner, with how many cards are left.
    fn draw_deck(&self, painter: &Painter, deck: Rect, font: f32, label_middle: f32) {
        let count = self.state.deck.len();
        let galley = painter.layout_no_wrap("Deck".to_string(), ui::bold(font), LABEL);
        let right = deck.left() + galley.size().x;
        painter.galley(pos2(deck.left(), label_middle - galley.size().y / 2.0), galley, LABEL);
        painter.extend(ui::pill(painter, &count.to_string(), font, theme::WHITE, total_fill(), right + 6.0, label_middle, 0.5).0);
        dashed_rect(painter, deck.shrink(0.5), deck_edge());
        let layers = count.div_ceil(12).min(3);
        for layer in 0..layers {
            let offset = ((layers - 1 - layer) * 2) as f32;
            pictures::card_back(painter, deck.translate(vec2(-offset, -offset)));
        }
    }

    /// The rules on the felt, or once a round is over, the big line saying how it went.
    fn draw_middle(&self, painter: &Painter, middle: Rect, width: f32) {
        let state = &self.state;
        let Some(result) = state.result.filter(|_| state.phase == Phase::Ready) else {
            let size = (width * 0.016).round().clamp(10.0, 14.0);
            let rules = "TWENTY-ONE PAYS 3 TO 2 · DEALER STANDS ON 17";
            pictures::spaced_text(painter, rules, size, felt_text(), 0.1, middle.center().x, middle.center().y + size * 0.36);
            return;
        };
        let rules = &self.rules;
        let title = match result {
            Outcome::Natural => "Twenty-one!",
            Outcome::Win if (rules.is_bust)(&state.dealer) => "Dealer busts",
            Outcome::Win => "You win",
            Outcome::Push => "Push",
            Outcome::Lose if (rules.is_bust)(&state.player) => "Bust",
            Outcome::Lose => "Dealer wins",
        };
        let size = (width * 0.036).round().clamp(20.0, 32.0);
        let galley = painter.layout_no_wrap(title.to_string(), ui::bold(size), theme::WHITE);
        let title_width = galley.size().x;
        let delta = match state.won {
            0 => None,
            won @ 1.. => Some((format!("+{won}"), ON_GREEN, theme::GREEN)),
            won => Some((format!("−{}", -(won as i64)), ON_RED, theme::RED)),
        };
        let small = (size * 0.75).round();
        let gap = (size * 0.6).round();
        let pill_shapes = delta.map(|(text, color, fill)| ui::pill(painter, &text, small, color, fill, 0.0, 0.0, 0.55));
        let total = title_width + pill_shapes.as_ref().map_or(0.0, |(_, right)| gap + right);
        let left = middle.center().x - total / 2.0;
        let mut shapes = vec![Shape::galley(pos2(left, middle.center().y - galley.size().y / 2.0), galley, theme::WHITE)];
        if let Some((pill_shapes, _)) = pill_shapes {
            let offset = vec2(left + title_width + gap, middle.center().y);
            shapes.extend(pill_shapes.into_iter().map(|mut shape| {
                shape.translate(offset);
                shape
            }));
        }
        // A natural ends the round before the deal has landed: wait a little longer.
        let wait = if state.player.len() == 2 && state.dealer.len() == 2 { BANNER_WAIT_NATURAL } else { BANNER_WAIT };
        ui::popped(painter, shapes, middle.center(), (self.banner_age - wait) / BANNER_POP);
    }
}

/// A rectangle's outline in short dashes: the deck's place, once it's empty.
fn dashed_rect(painter: &Painter, rect: Rect, color: Color32) {
    let corner = rect.width() * 0.07;
    let stroke = Stroke::new(1.0, color);
    let sides = [
        [pos2(rect.left() + corner, rect.top()), pos2(rect.right() - corner, rect.top())],
        [pos2(rect.left() + corner, rect.bottom()), pos2(rect.right() - corner, rect.bottom())],
        [pos2(rect.left(), rect.top() + corner), pos2(rect.left(), rect.bottom() - corner)],
        [pos2(rect.right(), rect.top() + corner), pos2(rect.right(), rect.bottom() - corner)],
    ];
    for side in sides {
        painter.extend(Shape::dashed_line(&side, stroke, 4.0, 4.0));
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        self.animate(seconds);
        let state = self.state.clone();

        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let column_width = area.width().min(MAX_WIDTH);
        let column = Rect::from_min_size(pos2(area.center().x - column_width / 2.0, area.top()), vec2(column_width, area.height()));
        let stats = [("Chips", state.chips.to_string()), ("Bet", state.bet.to_string()), ("Best", state.best.to_string())];
        let top = ui::header(ui, column, "Twenty-One", &stats) + 24.0;

        // Sizes follow the width of the table, as on the web, unless the height is short.
        let width = column.width() - 20.0;
        let narrow = width <= 544.0;
        let label_height = if narrow { 24.0 } else { 28.0 };
        let (pad_x, pad_y, gap) = if narrow { (width * 0.025, width * 0.025, width * 0.03) } else { (width * 0.03, width * 0.02, width * 0.04) };
        let fixed = 2.0 * pad_y + 2.0 * (label_height + 6.0) + MIDDLE;
        let room = area.bottom() - 58.0 - 40.0 - top;
        let card_width = (width * if narrow { 0.185 } else { 0.13 }).min((room - fixed) / 2.8).max(30.0).floor();
        let card = vec2(card_width, (card_width * 1.4).round());
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top), vec2(width, (fixed + 2.0 * card.y).round()));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);

        let left = board.left() + pad_x;
        let side = board.right() - pad_x - card.x;
        let hand_width = side - gap - left;
        let dealer_y = board.top() + pad_y + label_height + 6.0;
        let middle_y = dealer_y + card.y;
        let player_y = middle_y + MIDDLE;
        let deck = Rect::from_min_size(pos2(side.round(), dealer_y.round()), card);
        let font = (width * 0.02).round().clamp(13.0, 16.0);
        let painter = ui.painter().clone();

        let label_middle = board.top() + pad_y + label_height / 2.0;
        self.draw_label(&painter, "Dealer", Who::Dealer, left, label_middle, font);
        self.draw_hand(&painter, Who::Dealer, left, dealer_y, hand_width, card, deck, seconds);
        self.draw_deck(&painter, deck, font, label_middle);
        self.draw_middle(&painter, Rect::from_min_size(pos2(board.left(), middle_y.round()), vec2(board.width(), MIDDLE)), width);
        self.draw_hand(&painter, Who::Player, left, player_y, hand_width, card, deck, seconds);
        let you_middle = player_y + card.y + 6.0 + label_height / 2.0;
        self.draw_label(&painter, "You", Who::Player, left, you_middle, font);
        let chip_center = pos2(side + card.x / 2.0, player_y + card.y / 2.0);
        pictures::chip(&painter, chip_center, card.x.min(76.0), &state.bet.to_string());
        painter.text(pos2(chip_center.x, you_middle), Align2::CENTER_CENTER, "Bet", ui::bold(font), LABEL);

        // The line under the table, and the controls.
        let over = self.is_over();
        let readout = self.describe() + if over { " Out of chips." } else { "" };
        painter.text(pos2(column.left(), board.bottom() + 20.0), Align2::LEFT_TOP, readout, ui::regular(16.0), theme::MUTED);
        let row = Rect::from_min_size(pos2(column.left(), board.bottom() + 58.0), vec2(column.width(), 40.0));
        let can_bet = state.phase == Phase::Ready && !over;
        let mut action = None;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            // The bets: you can't pick a bet you can't pay.
            let labels = BETS.map(|bet| bet.to_string());
            let labels = labels.each_ref().map(String::as_str);
            let affordable = BETS.map(|bet| can_bet && bet <= state.chips);
            let selected = BETS.iter().position(|&bet| bet == state.bet);
            if let Some(index) = ui::choice_row_each(ui, "Bet", &labels, selected, &affordable) {
                action = Some(Action::PickBet(BETS[index]));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                if ui::button(ui, "New game", Look::Plain, true).clicked() {
                    action = Some(Action::NewGame);
                }
                if ui::key_button(ui, "Deal", "enter", Look::Primary, can_bet).clicked() {
                    action = Some(Action::Deal);
                }
                let playing = state.phase == Phase::Player;
                if ui::key_button(ui, "Stand", "S", Look::Plain, playing).clicked() {
                    action = Some(Action::Stand);
                }
                if ui::key_button(ui, "Hit", "H", Look::Plain, playing && !state.deck.is_empty()).clicked() {
                    action = Some(Action::Hit);
                }
            });
        });

        // The end of the game.
        if over && self.over_for > RESULT_WAIT {
            let badge = (state.peak > state.best_before).then_some("New best");
            let lines = ["The most chips you had in this game:".to_string()];
            if ui::result_panel(ui, board, "Out of chips", &lines, Some(state.peak.to_string()), badge, "New game") {
                action = Some(Action::NewGame);
            }
        }

        if let Some(action) = action {
            self.act(action);
        }
        // Something moves, or a button just changed the game: draw again soon.
        if self.busy || self.state != state {
            ui.ctx().request_repaint();
        }
    }
}
