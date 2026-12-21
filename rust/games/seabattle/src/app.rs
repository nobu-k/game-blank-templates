//! Sea Battle on the screen: both grids side by side, the fleets, the shots,
//! the buttons and the computer. Every rule comes from self.rules, so this
//! runs on a learner's functions too.

use kit::egui::{Align, Align2, CursorIcon, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Stroke, Ui, UiBuilder, pos2, vec2};
use kit::{Random, theme, ui};

use crate::describe::{COLUMN_NAMES, cell_name, name_of, ship_name, ship_with_length};
use crate::model::{Cell, Direction, FLEET, GameState, LEVELS, Level, Phase, SIZE, Ship, ShotResult, Side};
use crate::shapes::{self, Look, Status};
use crate::state::{self, Problem};
use crate::{Rules, saved};

/// How long the computer seems to aim, in seconds.
const COMPUTER_DELAY: f32 = 0.65;
/// How long the last shot shows before the result covers the enemy's grid.
const RESULT_DELAY: f32 = 0.7;
const SHOT_SECONDS: f32 = 0.22;
const LAST_SECONDS: f32 = 0.5;
/// Between the two grids.
const GAP: f32 = 24.0;
/// Where the keyboard cursor starts: E5.
const START: Cell = Cell { col: 4, row: 4 };
const NOTE: &str = "The enemy fleet hides here. Place your ships, then start the battle.";

/// One of the two grids: yours, or the enemy's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Grid {
    Own,
    Target,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Source {
    Mouse,
    Keyboard,
}

/// How the cursor on a grid looks: a square to fire at, one fired at
/// before, or where the ship you place goes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CursorLook {
    Aim,
    Taken,
    Anchor,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Cursor {
    side: Grid,
    cell: Cell,
    source: Source,
    /// How many ships you had placed when the cursor got here.
    placed: usize,
}

enum Action {
    Level(Level),
    Turn,
    Random,
    Undo,
    Start,
    NewGame,
}

fn level_name(level: Level) -> &'static str {
    match level {
        Level::Easy => "Easy",
        Level::Hard => "Hard",
    }
}

fn clamp(value: i32) -> i32 {
    value.clamp(0, SIZE - 1)
}

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    /// Counts the changes to the state.
    version: u64,
    cursor: Option<Cursor>,
    /// The grid the mouse was over last, to notice when it leaves.
    hovering: Option<Grid>,
    last_pointer: Option<Pos2>,
    /// The state the computer is aiming in, the square it picked, and for how long.
    plan_for: Option<u64>,
    plan: Option<Cell>,
    aiming: f32,
    /// The state in which the computer found no square to fire at, if any.
    stuck_on: Option<u64>,
    /// How long ago each shot at your grid and at the enemy's was fired, oldest first.
    shot_ages: [Vec<f32>; 2],
    over_for: f32,
    cell: f32,
    margin: f32,
    own_rect: Rect,
    target_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let state = state::start_game(&rules, saved::load_level(), saved::load_tally(), &mut || random.next_f64());
        App {
            rules,
            random,
            state,
            version: 0,
            cursor: None,
            hovering: None,
            last_pointer: None,
            plan_for: None,
            plan: None,
            aiming: 0.0,
            stuck_on: None,
            shot_ages: [Vec::new(), Vec::new()],
            over_for: 0.0,
            cell: 40.0,
            margin: 28.0,
            own_rect: Rect::NOTHING,
            target_rect: Rect::NOTHING,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Where a grid's labels and squares were drawn last time.
    pub fn grid_rect(&self, side: Grid) -> Rect {
        match side {
            Grid::Own => self.own_rect,
            Grid::Target => self.target_rect,
        }
    }

    /// The middle of a square of a grid on the screen.
    pub fn cell_center(&self, side: Grid, cell: Cell) -> Pos2 {
        let rect = self.grid_rect(side);
        rect.min + vec2(self.margin + (cell.col as f32 + 0.5) * self.cell, self.margin + (cell.row as f32 + 0.5) * self.cell)
    }

    fn cell_at(&self, side: Grid, pos: Pos2) -> Option<Cell> {
        let rect = self.grid_rect(side);
        let col = ((pos.x - rect.left() - self.margin) / self.cell).floor() as i32;
        let row = ((pos.y - rect.top() - self.margin) / self.cell).floor() as i32;
        let cell = Cell { col, row };
        state::is_on_grid(cell).then_some(cell)
    }

    // Actions

    fn set_state(&mut self, next: GameState) {
        if next == self.state {
            return;
        }
        if next.tally != self.state.tally {
            saved::save_tally(&next.tally);
        }
        if next.level != self.state.level {
            saved::save_level(next.level);
        }
        self.state = next;
        self.version += 1;
    }

    fn act(&mut self, action: Action) {
        let random = &mut self.random;
        let next = match action {
            Action::Level(level) => state::choose_level(&self.rules, &self.state, level),
            Action::Turn => state::turn(&self.state),
            Action::Random => state::random_placement(&self.rules, &self.state, &mut || random.next_f64()),
            Action::Undo => state::undo(&self.state),
            Action::Start => state::start_battle(&self.state),
            Action::NewGame => state::new_game(&self.rules, &self.state, &mut || random.next_f64()),
        };
        if matches!(action, Action::Start | Action::NewGame) {
            self.cursor = None;
        }
        self.set_state(next);
    }

    fn pick(&mut self, side: Grid, cell: Cell, source: Source) {
        match side {
            Grid::Own => self.set_state(state::place(&self.rules, &self.state, cell)),
            Grid::Target => {
                self.set_state(state::fire(&self.rules, &self.state, cell));
                let placed = self.state.player_fleet.len();
                self.cursor = (source == Source::Keyboard).then_some(Cursor { side, cell, source, placed });
            }
        }
    }

    fn point(&mut self, side: Grid, cell: Option<Cell>, source: Source) {
        let placed = self.state.player_fleet.len();
        self.cursor = cell.map(|cell| Cursor { side, cell, source, placed });
    }

    // What the state says

    fn is_placing(&self) -> bool {
        self.state.phase == Phase::Placing
    }

    fn winner(&self) -> Option<Side> {
        state::winner_of(&self.rules, &self.state)
    }

    fn turn(&self) -> Option<Side> {
        state::whose_turn(&self.rules, &self.state)
    }

    /// Your grid while you place your fleet, the computer's grid in battle.
    fn active_side(&self) -> Option<Grid> {
        if self.is_placing() {
            Some(Grid::Own)
        } else if self.turn() == Some(Side::Player) {
            Some(Grid::Target)
        } else {
            None
        }
    }

    /// The cursor, if it's on the grid that takes clicks and keys now. Once a
    /// ship is placed, the next one shows up where the mouse goes next, not on
    /// top of it. The keyboard cursor stays.
    fn pointed(&self) -> Option<Cursor> {
        let cursor = self.cursor?;
        let stale = cursor.source != Source::Keyboard && cursor.placed != self.state.player_fleet.len();
        (Some(cursor.side) == self.active_side() && !stale).then_some(cursor)
    }

    /// The ship you'd place where you point, if you're placing.
    fn ghost(&self) -> Option<Ship> {
        let pointed = self.pointed()?;
        if self.is_placing() { state::next_ship(&self.state, pointed.cell) } else { None }
    }

    fn problem(&self) -> Option<Problem> {
        self.ghost().and_then(|ghost| state::placement_problem(&self.rules, ghost, &self.state.player_fleet))
    }

    fn is_taken(&self) -> bool {
        self.pointed().is_some_and(|pointed| pointed.side == Grid::Target && (self.rules.has_cell)(&self.state.player_shots, pointed.cell))
    }

    /// The cursor drawn on a grid, and how it looks.
    pub fn shown_cursor(&self, side: Grid) -> Option<(Cell, CursorLook)> {
        let pointed = self.pointed().filter(|pointed| pointed.side == side)?;
        match side {
            Grid::Own => (pointed.source != Source::Mouse).then_some((pointed.cell, CursorLook::Anchor)),
            Grid::Target => Some((pointed.cell, if self.is_taken() { CursorLook::Taken } else { CursorLook::Aim })),
        }
    }

    pub fn result_shows(&self) -> bool {
        self.winner().is_some() && self.over_for > RESULT_DELAY
    }

    // What the line under the grids says

    fn describe_player_shot(&self) -> String {
        let Some(&cell) = self.state.player_shots.last() else { return String::new() };
        let where_ = cell_name(cell);
        let fleet = &self.state.computer_fleet;
        match state::shot_result(&self.rules, fleet, &self.state.player_shots, cell) {
            ShotResult::Miss => format!("You fired at {where_}: a miss."),
            ShotResult::Hit => format!("You fired at {where_}: a hit!"),
            ShotResult::Sunk => {
                let name = (self.rules.ship_at)(fleet, cell).map_or("ship", |ship| name_of(fleet, ship));
                format!("You fired at {where_} and sank their {name}!")
            }
        }
    }

    fn describe_computer_shot(&self) -> String {
        let Some(&cell) = self.state.computer_shots.last() else { return String::new() };
        let where_ = cell_name(cell);
        let fleet = &self.state.player_fleet;
        let result = state::shot_result(&self.rules, fleet, &self.state.computer_shots, cell);
        let name = (self.rules.ship_at)(fleet, cell).map_or("ship", |ship| name_of(fleet, ship));
        match result {
            ShotResult::Miss => format!("The computer fired at {where_} and missed."),
            ShotResult::Hit => format!("The computer hit your {name} at {where_}."),
            ShotResult::Sunk => format!("The computer sank your {name} at {where_}."),
        }
    }

    fn describe_placing(&self) -> String {
        let index = self.state.player_fleet.len();
        let name = ship_name(index);
        if let (Some(_), Some(pointed)) = (self.ghost(), self.pointed()) {
            match self.problem() {
                Some(Problem::OffTheGrid) => return format!("The {name} doesn’t fit there: it would stick out of the grid."),
                Some(Problem::Touching) => return format!("The {name} can’t go there: ships can’t touch, not even at a corner."),
                None if pointed.source == Source::Keyboard => {
                    return format!("{}: press Enter to place your {name} here, or R to turn it.", cell_name(pointed.cell));
                }
                None => {}
            }
        }
        if index < FLEET.len() {
            let end = if self.state.direction == Direction::Across { "left" } else { "top" };
            return format!("Place your {}: pick the square for its {end} end.", ship_with_length(index));
        }
        "Your fleet is ready. Start the battle, or change it with Random or Undo.".into()
    }

    fn describe_battle(&self) -> String {
        match self.winner() {
            Some(Side::Player) => return format!("{} That was their last ship.", self.describe_player_shot()),
            Some(Side::Computer) => return format!("{} That was your last ship.", self.describe_computer_shot()),
            None => {}
        }
        let Some(&last) = self.state.player_shots.last() else {
            return "The battle is on! Fire at the enemy waters: click a square, or use the arrow keys and Enter.".into();
        };
        let mut parts = Vec::new();
        let pointed = self.pointed();
        if let Some(pointed) = pointed.filter(|pointed| self.is_taken() && pointed.cell != last) {
            parts.push(format!("You fired at {} before.", cell_name(pointed.cell)));
        } else if let Some(pointed) = pointed.filter(|pointed| pointed.source == Source::Keyboard) {
            parts.push(format!("Aiming at {}.", cell_name(pointed.cell)));
        }
        parts.push(self.describe_player_shot());
        if self.turn() == Some(Side::Computer) {
            let stuck = self.stuck_on == Some(self.version);
            parts.push(if stuck { "The computer can’t find a square to fire at." } else { "The computer is aiming…" }.into());
        } else {
            parts.push(self.describe_computer_shot());
        }
        parts.retain(|part| !part.is_empty());
        parts.join(" ")
    }

    pub fn readout(&self) -> String {
        if self.is_placing() { self.describe_placing() } else { self.describe_battle() }
    }

    // Input

    fn handle_keys(&mut self, ui: &Ui) {
        let Some(side) = self.active_side() else { return };
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, (dx, dy)) in [(Key::ArrowLeft, (-1, 0)), (Key::ArrowRight, (1, 0)), (Key::ArrowUp, (0, -1)), (Key::ArrowDown, (0, 1))] {
            if pressed(key) {
                let cell = match self.shown_cursor(side) {
                    Some((cell, _)) => Cell { col: clamp(cell.col + dx), row: clamp(cell.row + dy) },
                    None => START,
                };
                self.point(side, Some(cell), Source::Keyboard);
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            match self.shown_cursor(side) {
                Some((cell, _)) => self.pick(side, cell, Source::Keyboard),
                None => self.point(side, Some(START), Source::Keyboard),
            }
        }
        if side == Grid::Own && (pressed(Key::R) || ui.input_mut(|input| input.consume_key(Modifiers::SHIFT, Key::R))) {
            self.act(Action::Turn);
        }
    }

    fn handle_mouse(&mut self, ui: &Ui) {
        let responses = [Grid::Own, Grid::Target].map(|side| ui.interact(self.grid_rect(side), ui.id().with(side as u8), Sense::click()));
        let pointer = ui.input(|input| input.pointer.latest_pos());
        let moved = pointer != self.last_pointer;
        self.last_pointer = pointer;
        let Some(side) = self.active_side() else {
            if responses[1].hovered() && self.turn() == Some(Side::Computer) {
                ui.ctx().set_cursor_icon(CursorIcon::Progress);
            }
            return;
        };
        let response = &responses[side as usize];
        let inside = pointer.filter(|pos| self.grid_rect(side).contains(*pos));
        if let Some(pos) = inside {
            if moved {
                let cell = self.cell_at(side, pos);
                if cell.is_none() || self.shown_cursor(side).map(|(shown, _)| shown) != cell {
                    self.point(side, cell, Source::Mouse);
                }
            }
            self.hovering = Some(side);
            ui.ctx().set_cursor_icon(CursorIcon::PointingHand);
        } else if moved && let Some(was) = self.hovering.take() {
            // The mouse left the grid it was over.
            if was == side {
                self.cursor = None;
            }
        }
        if response.clicked()
            && !self.result_shows()
            && let Some(cell) = response.interact_pointer_pos().and_then(|pos| self.cell_at(side, pos))
        {
            self.pick(side, cell, Source::Mouse);
        }
    }

    // Time

    /// Moves the animations on, and lets the computer fire. Returns whether
    /// anything is still changing.
    fn animate(&mut self, seconds: f32) -> bool {
        let counts = [self.state.computer_shots.len(), self.state.player_shots.len()];
        for (ages, count) in self.shot_ages.iter_mut().zip(counts) {
            ages.truncate(count);
            ages.resize(count, 0.0);
            for age in ages.iter_mut() {
                *age = (*age + seconds).min(10.0);
            }
        }
        let has_winner = self.winner().is_some();
        self.over_for = if has_winner { self.over_for + seconds } else { 0.0 };
        let aiming = self.think(seconds);
        let fresh = self.shot_ages.iter().flatten().any(|&age| age < LAST_SECONDS);
        aiming || fresh || (has_winner && self.over_for <= RESULT_DELAY + 0.05)
    }

    /// The computer works out its square at once, so that an error in a step
    /// shows straight away, and fires a moment later. Returns whether it's
    /// still aiming.
    fn think(&mut self, seconds: f32) -> bool {
        if self.turn() != Some(Side::Computer) {
            self.plan_for = None;
            return false;
        }
        if self.plan_for != Some(self.version) {
            self.plan_for = Some(self.version);
            let random = &mut self.random;
            let state = &self.state;
            self.plan = state::computer_target(&self.rules, &state.player_fleet, &state.computer_shots, state.level, &mut || random.next_f64());
            self.aiming = 0.0;
        }
        self.aiming += seconds;
        if self.stuck_on == Some(self.version) {
            return false;
        }
        if self.aiming < COMPUTER_DELAY {
            return true;
        }
        let before = self.version;
        if let Some(cell) = self.plan.filter(|cell| state::is_on_grid(*cell)) {
            self.set_state(state::computer_fire(&self.rules, &self.state, cell));
        }
        if self.version == before {
            self.stuck_on = Some(before);
            return false;
        }
        true
    }

    // Drawing

    fn roster(&self, side: Grid) -> Vec<Status> {
        let (fleet, shots, placing) = match side {
            Grid::Own => (&self.state.player_fleet, &self.state.computer_shots, self.is_placing()),
            Grid::Target => (&self.state.computer_fleet, &self.state.player_shots, false),
        };
        (0..FLEET.len())
            .map(|index| match fleet.get(index) {
                Some(_) if placing => Status::Placed,
                None if placing => {
                    if index == fleet.len() {
                        Status::Next
                    } else {
                        Status::Waiting
                    }
                }
                Some(ship) if (self.rules.is_sunk)(*ship, shots) => Status::Sunk,
                _ => Status::Afloat,
            })
            .collect()
    }

    /// The ships drawn on a grid, with how they look.
    fn ships(&self, side: Grid) -> Vec<(Vec<Cell>, Look)> {
        let placing = self.is_placing();
        let mut ships = Vec::new();
        match side {
            Grid::Own => {
                for ship in &self.state.player_fleet {
                    let sunk = !placing && (self.rules.is_sunk)(*ship, &self.state.computer_shots);
                    ships.push(((self.rules.ship_cells)(*ship), if sunk { Look::Sunk } else { Look::Afloat }));
                }
                if let Some(ghost) = self.ghost() {
                    ships.push(((self.rules.ship_cells)(ghost), if self.problem().is_none() { Look::Ghost } else { Look::Blocked }));
                }
            }
            Grid::Target if !placing => {
                let over = self.winner().is_some();
                for ship in &self.state.computer_fleet {
                    if (self.rules.is_sunk)(*ship, &self.state.player_shots) {
                        ships.push(((self.rules.ship_cells)(*ship), Look::Sunk));
                    } else if over {
                        ships.push(((self.rules.ship_cells)(*ship), Look::Revealed));
                    }
                }
            }
            Grid::Target => {}
        }
        ships
    }

    fn draw_sea(&self, painter: &Painter, side: Grid, title: &str) {
        let rect = self.grid_rect(side);
        let (cell, margin) = (self.cell, self.margin);
        let unit = cell / 10.0;
        let frame = rect.expand(10.0);

        // The title and the list of ships beside it.
        let middle = frame.top() - 18.0;
        painter.text(pos2(frame.left(), middle), Align2::LEFT_CENTER, title, ui::bold(17.0), theme::TEXT);
        let statuses = self.roster(side);
        let widths: f32 = FLEET.iter().map(|&length| length as f32 * 12.0).sum::<f32>() + 5.0 * (FLEET.len() - 1) as f32;
        let mut x = frame.right() - widths;
        for (&length, status) in FLEET.iter().zip(statuses) {
            x += shapes::roster_ship(painter, x, middle, length, status, 12.0) + 5.0;
        }

        ui::board_frame(painter, rect);
        for index in 0..SIZE {
            let along = margin + (index as f32 + 0.5) * cell;
            let font = ui::bold((4.1 * unit).round());
            painter.text(rect.min + vec2(along, margin / 2.0), Align2::CENTER_CENTER, COLUMN_NAMES[index as usize], font.clone(), shapes::LABEL);
            painter.text(rect.min + vec2(margin / 2.0, along), Align2::CENTER_CENTER, (index + 1).to_string(), font, shapes::LABEL);
        }
        let origin = rect.min + vec2(margin, margin);
        let square = |each: Cell| Rect::from_min_size(origin + vec2(each.col as f32, each.row as f32) * cell, vec2(cell, cell));
        for row in 0..SIZE {
            for col in 0..SIZE {
                painter.rect_filled(square(Cell { col, row }).shrink(0.5 * unit), 1.6 * unit, theme::BOARD_LINE);
            }
        }

        for (cells, look) in self.ships(side) {
            let visible = state::on_grid(&cells);
            let (Some(left), Some(right)) = (visible.iter().map(|each| each.col).min(), visible.iter().map(|each| each.col).max()) else { continue };
            let top = visible.iter().map(|each| each.row).min().unwrap_or(0);
            let bottom = visible.iter().map(|each| each.row).max().unwrap_or(0);
            let outline = shapes::hull_outline(left as f32, top as f32, right as f32 + 1.0, bottom as f32 + 1.0);
            shapes::hull(painter, outline.into_iter().map(|point| origin + point.to_vec2() * unit).collect(), look, unit);
            if let Some(turret) = look.turret() {
                for each in &visible {
                    painter.circle_filled(square(*each).center(), 1.25 * unit, turret);
                }
            }
        }

        let (fleet, shots) = match side {
            Grid::Own => (&self.state.player_fleet, &self.state.computer_shots),
            Grid::Target => (&self.state.computer_fleet, &self.state.player_shots),
        };
        let ages = &self.shot_ages[side as usize];
        for (index, &shot) in shots.iter().enumerate() {
            if !state::is_on_grid(shot) {
                continue;
            }
            let grow = theme::ease_out(ages.get(index).copied().unwrap_or(1.0) / SHOT_SECONDS);
            let (scale, center) = ((0.3 + 0.7 * grow) * unit, square(shot).center());
            match state::shot_result(&self.rules, fleet, shots, shot) {
                ShotResult::Miss => {
                    painter.circle_stroke(center, 1.9 * scale, Stroke::new(1.1 * scale, shapes::SPLASH.gamma_multiply(grow)));
                }
                ShotResult::Hit => {
                    painter.circle_filled(center, 3.4 * scale, theme::RED.gamma_multiply(grow));
                    shapes::cross(painter, center, 1.55 * scale, 1.2 * scale, theme::RED_INK.gamma_multiply(grow));
                }
                ShotResult::Sunk => shapes::cross(painter, center, 2.1 * scale, 1.1 * scale, shapes::HULL.gamma_multiply(grow)),
            }
        }
        if let Some(&last) = shots.last().filter(|last| state::is_on_grid(**last)) {
            let grow = theme::ease_out(ages.last().copied().unwrap_or(1.0) / LAST_SECONDS);
            let frame = Rect::from_center_size(square(last).center(), vec2(9.0, 9.0) * unit * (2.0 - grow));
            ui::outline(painter, frame.expand(0.4 * unit), 2.0 * unit, 0.8 * unit, theme::YELLOW.gamma_multiply(grow));
        }

        if let Some((at, look)) = self.shown_cursor(side) {
            let place = square(at);
            match look {
                CursorLook::Aim => shapes::aim(painter, place.center(), 3.1 * unit, 4.2 * unit, 1.8 * unit, 0.9 * unit, 1.0),
                CursorLook::Taken => {
                    let outline = shapes::rounded_rect(place.shrink(0.5 * unit), 1.6 * unit);
                    ui::dashed_line(painter, &outline, true, Stroke::new(0.7 * unit, shapes::LABEL), 1.5 * unit, 1.0 * unit);
                }
                CursorLook::Anchor => ui::outline(painter, place.shrink(0.1 * unit), 2.0 * unit, 0.8 * unit, theme::WHITE),
            }
        }

        if side == Grid::Target && self.is_placing() {
            painter.rect_filled(frame, 14.0, shapes::SHADE);
            let lines = balanced_lines(painter, NOTE, frame.width() - 64.0);
            let height = 16.0 * 1.4;
            let top = frame.center().y - height * lines.len() as f32 / 2.0;
            for (index, line) in lines.iter().enumerate() {
                let at = pos2(frame.center().x, top + (index as f32 + 0.5) * height);
                painter.text(at, Align2::CENTER_CENTER, line, ui::bold(16.0), shapes::HULL);
            }
        }
    }
}

fn wrap_lines(painter: &Painter, text: &str, width: f32) -> Vec<String> {
    let measure = |line: &str| painter.layout_no_wrap(line.to_owned(), ui::bold(16.0), theme::TEXT).size().x;
    let mut lines: Vec<String> = Vec::new();
    for word in text.split_whitespace() {
        match lines.last_mut() {
            Some(line) if measure(&format!("{line} {word}")) <= width => {
                line.push(' ');
                line.push_str(word);
            }
            _ => lines.push(word.to_owned()),
        }
    }
    lines
}

/// Text broken into lines no wider than width, about as long as each other.
fn balanced_lines(painter: &Painter, text: &str, mut width: f32) -> Vec<String> {
    let count = wrap_lines(painter, text, width).len();
    while width > 40.0 && wrap_lines(painter, text, width - 10.0).len() == count {
        width -= 10.0;
    }
    wrap_lines(painter, text, width)
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);

        // Sizes: two square grids side by side, as big as fits above the controls.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let frame_top = area.top() + 66.0 + 40.0;
        let below = 12.0 + 24.0 + 16.0 + 40.0;
        let room = ((area.width() - GAP) / 2.0).min(area.bottom() - frame_top - below).max(220.0);
        self.cell = ((room - 20.0) / 10.7).floor();
        self.margin = (self.cell * 0.7).round();
        let inner = self.margin + SIZE as f32 * self.cell;
        let frame = inner + 20.0;
        let width = frame * 2.0 + GAP;
        let left = (area.center().x - width / 2.0).floor();
        let column = Rect::from_min_size(pos2(left, area.top()), vec2(width, area.height()));
        self.own_rect = Rect::from_min_size(pos2(left + 10.0, frame_top + 10.0), vec2(inner, inner));
        self.target_rect = self.own_rect.translate(vec2(frame + GAP, 0.0));

        self.handle_mouse(ui);
        let busy = self.animate(seconds);

        let score = self.state.tally[self.state.level as usize];
        let stats = [
            ("Their ships", (self.rules.ships_left)(&self.state.computer_fleet, &self.state.player_shots).to_string()),
            ("Your ships", (self.rules.ships_left)(&self.state.player_fleet, &self.state.computer_shots).to_string()),
            ("Wins", score.wins.to_string()),
            ("Losses", score.losses.to_string()),
        ];
        ui::header(ui, column, "Sea Battle", &stats);
        let painter = ui.painter().clone();
        self.draw_sea(&painter, Grid::Own, "Your fleet");
        self.draw_sea(&painter, Grid::Target, "Enemy waters");

        let y = frame_top + frame + 12.0;
        painter.text(pos2(left, y), Align2::LEFT_TOP, self.readout(), ui::regular(16.0), theme::MUTED);

        let mut action = None;
        let row = Rect::from_min_size(pos2(left, y + 24.0 + 16.0), vec2(width, 40.0));
        let level = self.state.level;
        let can_choose = self.turn().is_none();
        let placing = self.is_placing();
        let (count, complete) = (self.state.player_fleet.len(), state::is_fleet_complete(&self.state.player_fleet));
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            let selected = LEVELS.iter().position(|&each| each == level);
            if let Some(index) = ui::choice_row(ui, "Level", &LEVELS.map(level_name), selected, can_choose) {
                action = Some(Action::Level(LEVELS[index]));
            }
            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                ui.spacing_mut().item_spacing.x = 8.0;
                if placing {
                    if ui::button(ui, "Start battle", ui::Look::Primary, complete).clicked() {
                        action = Some(Action::Start);
                    }
                    if ui::button(ui, "Undo", ui::Look::Plain, count > 0).clicked() {
                        action = Some(Action::Undo);
                    }
                    if ui::button(ui, "Random", ui::Look::Plain, true).clicked() {
                        action = Some(Action::Random);
                    }
                    if ui::button(ui, "Turn", ui::Look::Plain, !complete).clicked() {
                        action = Some(Action::Turn);
                    }
                } else if ui::button(ui, "New game", ui::Look::Plain, true).clicked() {
                    action = Some(Action::NewGame);
                }
            });
        });

        if self.result_shows() {
            let (title, line) = if self.winner() == Some(Side::Player) {
                ("You win!", format!("You sank the enemy fleet with {} shots.", self.state.player_shots.len()))
            } else {
                ("The computer wins", format!("It sank your fleet with {} shots.", self.state.computer_shots.len()))
            };
            if ui::result_panel(ui, self.target_rect, title, &[line], None, None, "Play again") {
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
