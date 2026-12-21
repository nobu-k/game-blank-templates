//! Echo on the screen: the four pads, the numbers and the buttons. Every rule
//! comes from self.rules, so this runs on a learner's functions too.
//!
//! The web and Python versions play a tone for each pad. This version is
//! silent: the pads light up exactly as there, without sound.

use std::time::Duration;

use kit::egui::{self, Align, Align2, Event, Key, Layout, Modifiers, Rect, Sense, Ui, UiBuilder, pos2, vec2};
use kit::ui::{self, Look as ButtonLook};
use kit::{Random, storage, theme};

use crate::model::{GameState, Pad, Status};
use crate::pads::{PADS, pad_name};
use crate::pictures::{self, Look};
use crate::{Rules, state};

const BEST_KEY: &str = "echo.best";

/// How long a wrong pad shakes, and how far.
const SHAKE_SECONDS: f32 = 0.36;
const SHAKE: f32 = 5.0;
/// The ring around the pad that was due fades in and out, this long each way.
const PULSE_SECONDS: f32 = 0.7;

const DIGITS: [Key; 10] =
    [Key::Num0, Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];

/// What is going on, in words, under the board.
pub fn describe(state: &GameState) -> String {
    let round = state.sequence.len();
    match state.status {
        Status::Ready => "Press Start and watch the pads light up. Then press them in the same order: click them, or use keys 1 to 4.".into(),
        Status::Showing => {
            let right = if state.clock < 0.0 && !state.presses.is_empty() { "Right! " } else { "" };
            let pads = if round == 1 { "pad".to_owned() } else { format!("{round} pads") };
            format!("{right}Round {round}: watch the {pads}.")
        }
        Status::Repeating => format!("Your turn: {} of {round} pressed.", state.presses.len()),
        Status::Paused => "Paused. Press Space or P to go on: the pads play again.".into(),
        Status::Over => {
            let pressed = pad_name(state.presses.last().copied());
            match state::expected_pad(state) {
                None => format!("You pressed the {pressed}, one pad more than the sequence has."),
                Some(expected) => format!("You pressed the {pressed}, but the {} came next.", pad_name(Some(expected))),
            }
        }
    }
}

/// How far the wrong pad has moved sideways, seconds after the game ended.
fn shake_offset(seconds: f32) -> f32 {
    if seconds >= SHAKE_SECONDS {
        return 0.0;
    }
    // To the left by a quarter, to the right by three quarters, back by the end.
    let t = seconds / SHAKE_SECONDS;
    if t < 0.25 {
        -SHAKE * t / 0.25
    } else if t < 0.75 {
        -SHAKE + 2.0 * SHAKE * (t - 0.25) / 0.5
    } else {
        SHAKE * (1.0 - t) / 0.25
    }
}

/// The ring's opacity: from 0.3 up to 1 and back, over and over.
fn pulse(seconds: f32) -> f32 {
    let mut t = (seconds % (2.0 * PULSE_SECONDS)) / PULSE_SECONDS;
    if t > 1.0 {
        t = 2.0 - t;
    }
    0.3 + 0.7 * t * t * (3.0 - 2.0 * t)
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    saved_best: u32,
    over_for: f32,
    board_rect: Rect,
    pad_rects: [Rect; 4],
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let best = storage::get(BEST_KEY).filter(|best| *best > 0).unwrap_or(0) as u32;
        let state = state::start_game(best, 0);
        App {
            rules,
            random: Random::new(),
            saved_best: state.best,
            state,
            over_for: 0.0,
            board_rect: Rect::NOTHING,
            pad_rects: [Rect::NOTHING; 4],
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Changes the game, for tests.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// Where a pad was drawn last time.
    pub fn pad_rect(&self, pad: Pad) -> Rect {
        self.pad_rects[pad]
    }

    pub fn new_game(&mut self) {
        self.state = state::new_game(&self.rules, &self.state, self.random.next_f64());
    }

    fn start_or_pause(&mut self) {
        if self.state.status == Status::Ready {
            self.new_game();
        } else {
            self.state = state::toggle_pause(&self.state);
        }
    }

    fn press(&mut self, pad: Pad) {
        self.state = state::press(&self.rules, &self.state, pad, self.random.next_f64());
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let presses: Vec<(Key, Key, bool)> = ui.input(|input| {
            input
                .events
                .iter()
                .filter_map(|event| match event {
                    Event::Key { key, physical_key, pressed: true, repeat, modifiers }
                        if !(modifiers.ctrl || modifiers.alt || modifiers.command || modifiers.mac_cmd) =>
                    {
                        Some((*key, physical_key.unwrap_or(*key), *repeat))
                    }
                    _ => None,
                })
                .collect()
        });
        for (key, place, repeat) in presses {
            // Number keys go by their place, whatever the layout.
            let name = if DIGITS.contains(&place) { place } else { key };
            let can_start = matches!(self.state.status, Status::Ready | Status::Over);
            if let Some(pad) = (self.rules.pad_for_key)(name) {
                if !repeat {
                    self.press(pad);
                }
            } else if (key == Key::Space || key == Key::Enter) && can_start {
                self.new_game();
            } else if place == Key::P || key == Key::Space {
                self.state = state::toggle_pause(&self.state);
            } else {
                continue;
            }
            // So a button with the focus doesn't take the key too.
            ui.ctx().input_mut(|input| input.consume_key(Modifiers::NONE, key));
        }
    }

    fn update(&mut self, seconds: f32) {
        self.state = state::advance(&self.rules, &self.state, seconds as f64);
        self.over_for = if self.state.status == Status::Over { self.over_for + seconds } else { 0.0 };
        if self.state.best != self.saved_best {
            storage::set(BEST_KEY, i64::from(self.state.best));
            self.saved_best = self.state.best;
        }
    }

    /// The four pads in a 2 by 2 grid. Pressing down on one presses it.
    fn pads(&mut self, ui: &Ui, board: Rect) {
        let side = board.width();
        let padding = (side * 0.015).round().clamp(4.0, 10.0);
        let gap = (side * 0.035).round().clamp(8.0, 18.0);
        let size = ((side - padding * 2.0 - gap) / 2.0).floor();
        for (pad, rect) in self.pad_rects.iter_mut().enumerate() {
            let min = board.min + vec2(padding + (pad % 2) as f32 * (size + gap), padding + (pad / 2) as f32 * (size + gap));
            *rect = Rect::from_min_size(min, vec2(size, size));
        }

        let pointer_pressed = ui.input(|input| input.pointer.primary_pressed());
        let rects = self.pad_rects;
        let responses: [egui::Response; 4] = std::array::from_fn(|pad| ui.interact(rects[pad], ui.id().with(("pad", pad)), Sense::click()));
        for (pad, response) in responses.iter().enumerate() {
            if pointer_pressed && response.contains_pointer() {
                self.press(pad);
            }
        }

        let lit = state::light(&self.rules, &self.state).map(|light| light.pad);
        let over = self.state.status == Status::Over;
        let watching = self.state.status == Status::Showing;
        let wrong = if over { self.state.presses.last().copied() } else { None };
        let expected = if over { state::expected_pad(&self.state) } else { None };
        let painter = ui.painter();
        let blur = (side * 0.13).clamp(24.0, 72.0);
        if let Some(pad) = lit
            && pad < PADS.len()
        {
            pictures::glow(painter, self.pad_rects[pad], pad, blur);
        }
        for (pad, response) in responses.iter().enumerate() {
            let look = if lit == Some(pad) {
                Look::Lit
            } else if response.hovered() && !watching {
                Look::Hovered
            } else {
                Look::Dark
            };
            let mut rect = self.pad_rects[pad];
            if wrong == Some(pad) {
                rect = rect.translate(vec2(shake_offset(self.over_for), 0.0));
            }
            if response.is_pointer_button_down_on() {
                // Held down: a little smaller.
                rect = Rect::from_center_size(rect.center(), rect.size() * 0.97);
            }
            pictures::pad(painter, rect, pad, look);
            if expected == Some(pad) {
                pictures::dashed_ring(painter, self.pad_rects[pad], pulse(self.over_for));
            }
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        // Leaving the window pauses the playback, so no pad goes by unseen.
        if !ui.input(|input| input.focused) {
            self.state = state::pause(&self.state);
        }
        self.update(seconds);

        // A square board as big as fits, with room for the words and buttons below.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let side = (area.width() - 20.0).min(area.height() - 218.0).clamp(160.0, 524.0).floor();
        let column = Rect::from_min_size(pos2(area.center().x - side / 2.0 - 10.0, area.top()), vec2(side + 20.0, area.height()));
        let stats = [("Score", self.state.score.to_string()), ("Best", self.state.best.to_string())];
        let top = ui::header(ui, column, "Echo", &stats) + 14.0;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 10.0), vec2(side, side));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);
        let frame = board.expand(10.0);
        self.pads(ui, board);

        // The line under the board, and the buttons.
        let readout = describe(&self.state);
        ui::wrapped(ui.painter(), pos2(frame.left(), frame.bottom() + 12.0), &readout, ui::regular(16.0), theme::MUTED, frame.width());
        let row = Rect::from_min_size(pos2(frame.left(), frame.bottom() + 74.0), vec2(frame.width(), 40.0));
        // Where the web version has its sound button.
        let icon = Rect::from_min_size(pos2(row.left() + 2.0, row.center().y - 10.0), vec2(20.0, 20.0));
        pictures::speaker_off(ui.painter(), icon, theme::MUTED);
        ui.painter().text(pos2(icon.right() + 8.0, row.center().y), Align2::LEFT_CENTER, "No sound in this version", ui::regular(15.0), theme::MUTED);

        let status = self.state.status;
        let mut new_game = false;
        let mut toggle = false;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            new_game |= ui::button(ui, "New game", ButtonLook::Plain, true).clicked();
            let label = match status {
                Status::Ready => "Start",
                Status::Paused => "Resume",
                _ => "Pause",
            };
            let look = if status == Status::Ready { ui::Look::Primary } else { ui::Look::Plain };
            toggle |= ui::button_min_width(ui, label, look, status != Status::Over, 104.0).clicked();
        });

        // Over the board: the end of the game, or the pause.
        if status == Status::Over && self.over_for > 0.5 {
            let score = self.state.score as usize;
            let badge = self.state.is_record.then_some("New best");
            let lines = ["Longest sequence repeated".to_owned()];
            new_game |= ui::result_panel(ui, board, "Game over", &lines, Some(ui::count(score, "pad")), badge, "New game");
        } else if status == Status::Paused {
            let lines = ["The pads play again when you go on.".to_owned()];
            toggle |= ui::result_panel(ui, board, "Paused", &lines, None, None, "Resume");
        }

        if new_game {
            self.new_game();
        } else if toggle {
            self.start_or_pause();
        }
        if state::is_moving(&self.state) {
            ui.ctx().request_repaint();
        } else if status == Status::Over {
            // The wrong pad shakes, and the ring around the right one pulses.
            ui.ctx().request_repaint_after(Duration::from_millis(30));
        }
    }
}
