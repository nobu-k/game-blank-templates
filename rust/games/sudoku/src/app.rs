//! Sudoku on the screen: the grid, the keypad, the clock and the buttons.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::BTreeMap;
use std::time::Duration;

use kit::egui::text::{LayoutJob, TextFormat};
use kit::egui::{
    Align2, Color32, Direction, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui,
    UiBuilder, Vec2, WidgetInfo, WidgetType, pos2, vec2,
};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::model::{GameState, Grid, LEVELS, Level, Notice, Position};
use crate::{Rules, state};

/// How long the grid stays in view after the last digit, before the result shows.
const RESULT_DELAY: f64 = 0.5;
/// The column beside the grid, with the keypad and the buttons.
const PANEL: f32 = 252.0;
/// Room for two lines of text under the grid.
const READOUT: f32 = 46.0;

/// The grid is dark, so its colors are made for a dark background, as in the
/// web version's sudoku.css.
struct Inks {
    given: Color32,
    entered: Color32,
    revealed: Color32,
    pencil: Color32,
    house: Color32,
    same: Color32,
    chosen: Color32,
    box_line: Color32,
}

fn inks() -> Inks {
    Inks {
        given: theme::WHITE,
        entered: theme::mix(theme::WHITE, theme::BLUE, 0.55),
        revealed: theme::mix(theme::WHITE, theme::PURPLE, 0.75),
        pencil: theme::mix(theme::BOARD, theme::WHITE, 0.62),
        house: theme::mix(theme::BOARD, theme::BLUE, 0.17),
        same: theme::mix(theme::BOARD, theme::BLUE, 0.4),
        chosen: theme::mix(theme::BOARD, theme::YELLOW, 0.3),
        box_line: theme::mix(theme::BOARD, theme::WHITE, 0.4),
    }
}

fn best_key(level: Level) -> String {
    format!("sudoku.best.{}", level.id())
}

/// The best times saved earlier, leaving out anything that isn't one.
pub fn load_best() -> BTreeMap<Level, u32> {
    LEVELS.iter().filter_map(|&level| Some((level, u32::try_from(storage::get(&best_key(level))?).ok()?))).collect()
}

/// Whether two cells are in the same row, column or box, by the numbers that
/// row_of, col_of or box_of give them. In learning mode those start out as 9,
/// which is no row at all, so nothing lights up.
fn same_unit(a: usize, b: usize) -> bool {
    a == b && a < 9
}

fn place_of(cell: usize) -> String {
    let position = state::position_of(cell);
    format!("row {}, column {}", position.row + 1, position.col + 1)
}

/// The line under the grid: what just happened, or what is in the selected cell.
pub fn describe(state: &GameState, clashes: &[usize]) -> String {
    if state.shown.is_some() {
        return "Here’s the solution. The slanted digits are the ones you didn’t have.".into();
    }
    if state.ended_at.is_some() {
        return "Solved! Every row, column and box holds 1 to 9.".into();
    }
    if let Some(notice) = state.notice {
        return match notice {
            Notice::Hint { cell, digit } => format!("Hint: only {digit} fits in {}.", place_of(cell)),
            Notice::Wrong { cell } => {
                format!("The {} in {} doesn’t belong there.", state.grid.get(cell).copied().unwrap_or(0), place_of(cell))
            }
            Notice::Stuck => {
                "No empty cell has just one digit that fits. Look for a digit with only one place left in a row, column or box.".into()
            }
            Notice::Given => "That digit came with the puzzle, so it stays.".into(),
            Notice::Filled => "Erase the digit first to pencil in marks.".into(),
            Notice::NoSolution => "The solver found no solution.".into(),
        };
    }
    let Some(selected) = state.selected else { return "Pick a cell, then a digit.".into() };
    let cell = state::cell_at(selected);
    let place = format!("Row {}, column {}", selected.row + 1, selected.col + 1);
    let digit = state.grid[cell];
    if digit == 0 {
        return if state.pencil { format!("{place}. Pencil is on: digits go in as marks.") } else { format!("{place} is empty.") };
    }
    let source = if state.givens[cell] != 0 { ", from the puzzle" } else { "" };
    let clash = if clashes.contains(&cell) { format!(", and it clashes with another {digit}") } else { String::new() };
    format!("{place}: {digit}{source}{clash}.")
}

/// A kit::ui::button that fills rect. Returns whether it was clicked.
fn button_at(ui: &mut Ui, rect: Rect, label: &str, look: Look, enabled: bool) -> bool {
    let layout = Layout::centered_and_justified(Direction::LeftToRight);
    ui.scope_builder(UiBuilder::new().max_rect(rect).layout(layout), |ui| {
        // Less room beside the label than usual, so Medium fits a third of the column.
        ui.spacing_mut().button_padding.x = 4.0;
        ui::button(ui, label, look, enabled).clicked()
    })
    .inner
}

/// Something the player asked for, done once the frame is drawn.
enum Action {
    Select(Position),
    Move(i32, i32),
    /// A digit for the selected cell. 0 erases.
    Enter(u8),
    Pencil,
    FillMarks,
    Hint,
    GiveUp,
    NewGame(Level),
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// The time, in seconds. The clock and the result panel go by it.
    now: f64,
    /// Whether the clock has been read yet: the game starts with the first frame.
    started: bool,
    /// The grid with its border.
    board_rect: Rect,
    /// The size of a cell.
    cell: f32,
    /// The clashing cells of the last grid they were worked out for.
    clashes: Option<(Grid, Vec<usize>)>,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let level = LEVELS[0];
        let number = state::pick_puzzle(level, None, random.next_f64());
        App {
            rules,
            random,
            state: state::start_game(level, number, load_best(), 0.0),
            now: 0.0,
            started: false,
            board_rect: Rect::NOTHING,
            cell: 1.0,
            clashes: None,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Starts the given puzzle of a level.
    pub fn new_game(&mut self, level: Level, number: usize) {
        self.state = state::new_game(&self.state, level, number, self.now);
    }

    /// Where a cell was drawn last time.
    pub fn cell_rect(&self, cell: usize) -> Rect {
        let edge = |index: usize| index as f32 * (self.cell + 1.0) + (index / 3) as f32 * 2.0;
        let min = self.board_rect.min + vec2(2.0 + edge(cell % 9), 2.0 + edge(cell / 9));
        Rect::from_min_size(min, Vec2::splat(self.cell))
    }

    /// The middle of a cell on the screen.
    pub fn cell_center(&self, cell: usize) -> Pos2 {
        self.cell_rect(cell).center()
    }

    fn position_at(&self, pos: Pos2) -> Option<Position> {
        if !self.board_rect.contains(pos) {
            return None;
        }
        let index = |value: f32, start: f32| {
            (0..9).rev().find(|&index| value >= start + index as f32 * (self.cell + 1.0) + (index / 3) as f32 * 2.0).unwrap_or(0)
        };
        Some(Position { row: index(pos.y, self.board_rect.top() + 2.0), col: index(pos.x, self.board_rect.left() + 2.0) })
    }

    fn apply(&mut self, action: Action) {
        let before = self.state.best.clone();
        let (rules, now) = (&self.rules, self.now);
        self.state = match action {
            Action::Select(position) => state::select(&self.state, position),
            Action::Move(rows, cols) => state::move_by(&self.state, rows, cols),
            Action::Enter(digit) => state::enter(rules, &self.state, digit, now),
            Action::Pencil => state::toggle_pencil(&self.state),
            Action::FillMarks => state::fill_marks(rules, &self.state),
            Action::Hint => state::hint(rules, &self.state, now),
            Action::GiveUp => state::give_up(rules, &self.state, now),
            Action::NewGame(level) => {
                let last = (level == self.state.level).then_some(self.state.number);
                let number = state::pick_puzzle(level, last, self.random.next_f64());
                state::new_game(&self.state, level, number, now)
            }
        };
        if self.state.best != before {
            for (level, seconds) in &self.state.best {
                storage::set(&best_key(*level), i64::from(*seconds));
            }
        }
    }

    fn keys(&self, ui: &Ui) -> Vec<Action> {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let mut actions = Vec::new();
        for (key, rows, cols) in [(Key::ArrowUp, -1, 0), (Key::ArrowDown, 1, 0), (Key::ArrowLeft, 0, -1), (Key::ArrowRight, 0, 1)] {
            if pressed(key) {
                actions.push(Action::Move(rows, cols));
            }
        }
        let digits = [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6, Key::Num7, Key::Num8, Key::Num9];
        for (digit, key) in (1..=9).zip(digits) {
            if pressed(key) {
                actions.push(Action::Enter(digit));
            }
        }
        if pressed(Key::Num0) || pressed(Key::Backspace) || pressed(Key::Delete) {
            actions.push(Action::Enter(0));
        }
        if pressed(Key::N) {
            actions.push(Action::Pencil);
        }
        actions
    }

    fn result_visible(&self) -> bool {
        self.state.shown.is_none() && self.state.ended_at.is_some_and(|ended| self.now - ended >= RESULT_DELAY)
    }

    /// The cells whose digit clashes, worked out again only when the grid changes.
    fn clashes(&mut self) -> Vec<usize> {
        if self.state.shown.is_some() {
            return Vec::new();
        }
        let grid = self.state.grid;
        match &self.clashes {
            Some((known, clashes)) if *known == grid => clashes.clone(),
            _ => {
                let clashes = (self.rules.conflicts)(&grid);
                self.clashes = Some((grid, clashes.clone()));
                clashes
            }
        }
    }

    fn draw_grid(&self, painter: &Painter, showing: &Grid, clashes: &[usize]) {
        let inks = inks();
        let state = &self.state;
        let rules = &self.rules;
        let played = state.shown.map(|_| state.grid);
        let inner = 9.0 * self.cell + 12.0;
        painter.rect_filled(self.board_rect, 4.0, inks.box_line);
        for top_left in [0, 3, 6, 27, 30, 33, 54, 57, 60] {
            painter.rect_filled(self.cell_rect(top_left).union(self.cell_rect(top_left + 20)), 0.0, theme::BOARD_LINE);
        }

        let chosen = state.selected.map(state::cell_at);
        let chosen_digit = chosen.map_or(0, |cell| showing[cell]);
        let units = |cell: usize| [(rules.row_of)(cell), (rules.col_of)(cell), (rules.box_of)(cell)];
        let chosen_units = chosen.map(units);
        let is_in_house = |cell: usize| chosen_units.is_some_and(|theirs| units(cell).iter().zip(theirs).any(|(&a, b)| same_unit(a, b)));

        let number_size = (inner * 0.064).round();
        let mark_size = (inner * 0.026).round().max(8.0);
        let outline = (inner * 0.006).round().clamp(2.0, 3.0);
        let corner = (inner * 0.028).round();
        for (cell, &digit) in showing.iter().enumerate() {
            let rect = self.cell_rect(cell);
            let fill = if Some(cell) == chosen {
                inks.chosen
            } else if digit != 0 && digit == chosen_digit {
                inks.same
            } else if is_in_house(cell) {
                inks.house
            } else {
                theme::BOARD
            };
            painter.rect_filled(rect, 0.0, fill);
            if Some(cell) == chosen {
                painter.rect_stroke(rect, 0.0, Stroke::new(outline, theme::YELLOW), StrokeKind::Inside);
            }

            if digit != 0 {
                if played.is_some_and(|played| played[cell] != digit) {
                    // A digit the player didn't have: slanted.
                    let mut job = LayoutJob::default();
                    let format = TextFormat { font_id: ui::regular(number_size), color: inks.revealed, italics: true, ..Default::default() };
                    job.append(&digit.to_string(), 0.0, format);
                    let galley = painter.layout_job(job);
                    painter.galley(rect.center() - galley.size() / 2.0, galley, inks.revealed);
                } else {
                    let color = if clashes.contains(&cell) {
                        theme::RED
                    } else if state.givens[cell] != 0 {
                        inks.given
                    } else {
                        inks.entered
                    };
                    painter.text(rect.center(), Align2::CENTER_CENTER, digit.to_string(), ui::bold(number_size), color);
                }
            } else if let Some(marks) = state.marks.get(cell) {
                let third = (self.cell - 4.0) / 3.0;
                for mark in 1..=9u8 {
                    if marks.contains(&mark) {
                        let index = (mark - 1) as f32;
                        let spot = rect.min + vec2(2.0 + third * (index % 3.0 + 0.5), 2.0 + third * ((index / 3.0).floor() + 0.5));
                        let color = if mark == chosen_digit { theme::YELLOW } else { inks.pencil };
                        painter.text(spot, Align2::CENTER_CENTER, mark.to_string(), ui::bold(mark_size), color);
                    }
                }
            }
            if clashes.contains(&cell) {
                // A red corner, so a clash shows by more than its color.
                let points = vec![pos2(rect.right() - corner, rect.top()), pos2(rect.right(), rect.top()), pos2(rect.right(), rect.top() + corner)];
                painter.add(Shape::convex_polygon(points, theme::RED, Stroke::NONE));
            }
        }
    }

    /// A digit of the keypad. With the pencil on, it looks like a pencil mark:
    /// small, in a corner. A digit that is all placed fades, but still works.
    fn key(&self, ui: &mut Ui, rect: Rect, digit: u8, is_complete: bool, enabled: bool) -> bool {
        let label = digit.to_string();
        let response = ui.interact(rect, ui.id().with(("digit", digit)), if enabled { Sense::click() } else { Sense::hover() });
        response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, enabled, &label));
        let mut painter = ui.painter().clone();
        if !enabled {
            painter.multiply_opacity(ui.visuals().disabled_alpha());
        }
        let edge = if enabled && response.hovered() { theme::ACCENT } else { theme::CONTROL_EDGE };
        painter.rect_filled(rect, 10.0, theme::CONTROL);
        painter.rect_stroke(rect, 10.0, Stroke::new(1.0, edge), StrokeKind::Inside);
        if self.state.pencil {
            painter.text(rect.min + vec2(7.0, 4.0), Align2::LEFT_TOP, &label, ui::bold(15.0), theme::MUTED);
        } else if is_complete {
            painter.text(rect.center(), Align2::CENTER_CENTER, &label, ui::regular(24.0), theme::MUTED);
        } else {
            painter.text(rect.center(), Align2::CENTER_CENTER, &label, ui::bold(24.0), theme::TEXT);
        }
        enabled && response.clicked()
    }

    /// The keypad and the tools at the top of the column, the level and the
    /// game buttons at its bottom.
    fn panel(&self, ui: &mut Ui, panel: Rect, showing: &Grid, actions: &mut Vec<Action>) {
        let over = state::is_over(&self.state);
        let key_width = ((panel.width() - 16.0) / 3.0).floor();
        for digit in 1..=9u8 {
            let index = (digit - 1) as f32;
            let min = panel.min + vec2((index % 3.0) * (key_width + 8.0), (index / 3.0).floor() * 60.0);
            let is_complete = showing.iter().filter(|&&each| each == digit).count() >= 9;
            if self.key(ui, Rect::from_min_size(min, vec2(key_width, 52.0)), digit, is_complete, !over) {
                actions.push(Action::Enter(digit));
            }
        }

        let half = ((panel.width() - 8.0) / 2.0).floor();
        let tool = |index: usize| {
            let min = panel.min + vec2((index % 2) as f32 * (half + 8.0), 188.0 + (index / 2) as f32 * 48.0);
            Rect::from_min_size(min, vec2(half, 40.0))
        };
        let pencil = if self.state.pencil { Look::Selected } else { Look::Plain };
        if button_at(ui, tool(0), "Pencil", pencil, !over) {
            actions.push(Action::Pencil);
        }
        if button_at(ui, tool(1), "Erase", Look::Plain, !over) {
            actions.push(Action::Enter(0));
        }
        if button_at(ui, tool(2), "Fill marks", Look::Plain, !over) {
            actions.push(Action::FillMarks);
        }
        if button_at(ui, tool(3), "Hint", Look::Plain, !over) {
            actions.push(Action::Hint);
        }

        let actions_y = panel.bottom() - 40.0;
        let levels_y = actions_y - 12.0 - 40.0;
        ui.painter().text(pos2(panel.left(), levels_y - 6.0), Align2::LEFT_BOTTOM, "Level", ui::regular(16.0), theme::MUTED);
        let third = ((panel.width() - 12.0) / 3.0).floor();
        for (index, level) in LEVELS.into_iter().enumerate() {
            let rect = Rect::from_min_size(pos2(panel.left() + index as f32 * (third + 6.0), levels_y), vec2(third, 40.0));
            let look = if level == self.state.level { Look::Selected } else { Look::Plain };
            if button_at(ui, rect, level.name(), look, true) {
                actions.push(Action::NewGame(level));
            }
        }
        if button_at(ui, Rect::from_min_size(pos2(panel.left(), actions_y), vec2(half, 40.0)), "Give up", Look::Plain, !over) {
            actions.push(Action::GiveUp);
        }
        let new_game = Rect::from_min_size(pos2(panel.left() + half + 8.0, actions_y), vec2(half, 40.0));
        if button_at(ui, new_game, "New game", Look::Plain, true) {
            actions.push(Action::NewGame(self.state.level));
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        self.now = ui.input(|input| input.time);
        if !self.started {
            // The game began when it first showed, whenever the window opened.
            self.started = true;
            self.state.started_at = self.now;
        }
        let mut actions = self.keys(ui);

        // Sizes: the grid gets whatever room the header, the readout and the column beside it leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let top = area.top() + 66.0 + 24.0;
        let side = (area.bottom() - top - 10.0 - 8.0 - READOUT).min(area.width() - 20.0 - 24.0 - PANEL).min(640.0);
        self.cell = ((side - 4.0 - 12.0) / 9.0).floor().max(12.0);
        let inner = 9.0 * self.cell + 12.0;
        let width = inner + 4.0 + 20.0 + 24.0 + PANEL;
        let left = (area.center().x - width / 2.0).round() + 10.0;
        self.board_rect = Rect::from_min_size(pos2(left, top), Vec2::splat(inner + 4.0));
        let frame = self.board_rect.expand(10.0);

        let showing = self.state.shown.unwrap_or(self.state.grid);
        let best = self.state.best.get(&self.state.level).map_or("–".to_owned(), |&seconds| state::format_time(seconds));
        let stats = [
            ("Time", state::format_time(state::seconds_taken(&self.state, self.now))),
            ("Best", best),
            ("Left", showing.iter().filter(|&&digit| digit == 0).count().to_string()),
        ];
        ui::header(ui, Rect::from_min_size(pos2(frame.left(), area.top()), vec2(width, 66.0)), "Sudoku", &stats);
        ui::board_frame(ui.painter(), self.board_rect);

        // The mouse picks a cell.
        let response = ui.interact(self.board_rect, ui.id().with("grid"), Sense::click());
        if response.clicked()
            && let Some(position) = response.interact_pointer_pos().and_then(|pos| self.position_at(pos))
        {
            actions.push(Action::Select(position));
        }

        let clashes = self.clashes();
        self.draw_grid(ui.painter(), &showing, &clashes);
        let readout = describe(&self.state, &clashes);
        ui::wrapped(ui.painter(), pos2(frame.left(), frame.bottom() + 8.0), &readout, ui::regular(16.0), theme::MUTED, frame.width());
        let panel = Rect::from_min_size(pos2(frame.right() + 24.0, frame.top()), vec2(PANEL, frame.height() + 8.0 + READOUT));
        self.panel(ui, panel, &showing, &mut actions);

        // The end of the game.
        if self.result_visible() {
            let seconds = state::seconds_taken(&self.state, self.now);
            let badge = self.state.is_record.then_some("New best");
            let lines = [format!("{} puzzle, in", self.state.level.name())];
            let after = if self.state.hints > 0 {
                vec![format!("With {}, so it", ui::count(self.state.hints as usize, "hint")), "doesn’t count for Best.".to_owned()]
            } else {
                Vec::new()
            };
            let score = Some(state::format_time(seconds));
            let panel = ui::Panel { title: "Solved!", lines: &lines, score, badge, notes: &after, buttons: &["New game"], ..ui::Panel::default() };
            if ui::result_panel_with(ui, self.board_rect, &panel).clicked.is_some() {
                actions.push(Action::NewGame(self.state.level));
            }
        }

        let changed = !actions.is_empty();
        for action in actions {
            self.apply(action);
        }

        // Wake up for the next tick of the clock, and for the result panel.
        if changed {
            ui.ctx().request_repaint();
        } else if let Some(ended) = self.state.ended_at {
            if self.now - ended < RESULT_DELAY {
                ui.ctx().request_repaint_after(Duration::from_secs_f64(RESULT_DELAY - (self.now - ended)));
            }
        } else {
            let into_second = (self.now - self.state.started_at).rem_euclid(1.0);
            ui.ctx().request_repaint_after(Duration::from_secs_f64(1.0 - into_second));
        }
    }
}
