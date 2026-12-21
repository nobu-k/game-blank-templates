//! Flood on the screen: the board, the numbers, the color buttons and the wave
//! of color that spreads from the top-left corner.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::{BTreeMap, HashMap, HashSet};

use kit::egui::{Align, Align2, Color32, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use kit::theme::{ease_out, mix};
use kit::ui::{self, Look};
use kit::{Random, storage, theme};

use crate::look::{capital_name, color_name, fill_of, shape_of};
use crate::model::{Board, COLORS, CORNER, Cell, DEFAULT_SIZE, GameState, SIZE_NAMES, SIZES};
use crate::{Rules, state};

/// How long a square takes to change color or join the region, and how much
/// later each diagonal starts than the one before: a wave from the corner.
const FADE_SECONDS: f32 = 0.24;
const WAVE_SECONDS: f32 = 0.009;
/// A square outside the region takes this much of its place; one inside, all of it.
const TILE: f32 = 0.88;
/// The size of a mark, as a share of its square.
const MARK: f32 = 0.52;
/// How strongly the marks of the region's squares show.
const REGION_MARK: f32 = 0.3;
/// The dark line under the region's white outline, and under the cursor's.
const SHADE: Color32 = Color32::from_rgba_unmultiplied_const(13, 22, 29, 204);
const PALETTE_HEIGHT: f32 = 48.0;
const SWATCH: f32 = 28.0;
/// The hinted color's button hops this many times, this long each.
const HOPS: f32 = 3.0;
const HOP_SECONDS: f32 = 0.7;

fn best_key(size: usize) -> String {
    format!("flood.best.{size}")
}

/// What the player points at: a square (with the mouse or the keyboard), or a color button.
#[derive(Clone, Copy, Debug, PartialEq)]
enum Pointer {
    Square { cell: Cell, keyboard: bool },
    Color(u8),
}

/// How one square looks, on its way from its last look to its new one: a new
/// color, or joining the region, fades in over FADE_SECONDS after a delay.
struct Square {
    color: u8,
    in_region: bool,
    start: (Color32, Color32, f32),
    age: f32,
}

impl Square {
    fn new(color: u8, in_region: bool) -> Self {
        let (fill, ink) = fill_of(color);
        Square { color, in_region, start: (fill, ink, if in_region { 1.0 } else { 0.0 }), age: FADE_SECONDS }
    }

    /// The fill, the mark's ink, and how far it has joined the region (0 to 1).
    fn now(&self) -> (Color32, Color32, f32) {
        let t = ease_out(self.age / FADE_SECONDS);
        let (fill, ink) = fill_of(self.color);
        let joined = if self.in_region { 1.0 } else { 0.0 };
        let (start_fill, start_ink, start_joined) = self.start;
        (mix(start_fill, fill, t), mix(start_ink, ink, t), start_joined + (joined - start_joined) * t)
    }

    fn change(&mut self, color: u8, in_region: bool, delay: f32) {
        if color != self.color || in_region != self.in_region {
            self.start = self.now();
            self.color = color;
            self.in_region = in_region;
            self.age = -delay;
        }
    }
}

/// What the rules say about one board. Worked out once per board, not every frame.
struct View {
    board: Board,
    /// color_at for every square, row by row.
    colors: Vec<Vec<u8>>,
    /// The region's cells, each once and all on the board, whatever region returns.
    region: Vec<Cell>,
    inside: HashSet<Cell>,
    current: u8,
    is_won: bool,
    /// region_size_after for each color, once it was asked for.
    after: HashMap<u8, usize>,
}

/// Something a button asks for, done once the frame is drawn.
type Action = Box<dyn FnOnce(&mut App)>;

pub struct App {
    rules: Rules,
    random: Random,
    state: GameState,
    pointer: Option<Pointer>,
    squares: Vec<Vec<Square>>,
    view: Option<View>,
    shown_hint: Option<u8>,
    hint_for: f32,
    over_for: f32,
    board_rect: Rect,
    palette_rects: Vec<Rect>,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let mut random = Random::new();
        let best: BTreeMap<usize, u32> =
            SIZES.iter().filter_map(|&size| storage::get(&best_key(size)).filter(|moves| *moves > 0).map(|moves| (size, moves as u32))).collect();
        let board = state::create_board(&rules, DEFAULT_SIZE, &mut || random.next_f64());
        App {
            rules,
            random,
            state: state::start_game(DEFAULT_SIZE, board, best),
            pointer: None,
            squares: Vec::new(),
            view: None,
            shown_hint: None,
            hint_for: 0.0,
            over_for: 0.0,
            board_rect: Rect::NOTHING,
            palette_rects: Vec::new(),
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// For tests: play on a board that is known.
    pub fn set_state(&mut self, state: GameState) {
        self.state = state;
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// The middle of a square on the screen.
    pub fn cell_center(&self, cell: Cell) -> Pos2 {
        let size = self.board_rect.width() / self.lines() as f32;
        self.board_rect.min + vec2((cell.col as f32 + 0.5) * size, (cell.row as f32 + 0.5) * size)
    }

    /// The middle of a color's button.
    pub fn palette_center(&self, color: u8) -> Pos2 {
        self.palette_rects.get(color as usize).map_or(Pos2::ZERO, Rect::center)
    }

    pub fn new_game(&mut self, size: usize) {
        let random = &mut self.random;
        self.state = state::new_game(&self.rules, &self.state, size, &mut || random.next_f64());
    }

    fn restart(&mut self) {
        self.state = state::restart(&self.state);
    }

    pub fn hint(&mut self) {
        self.state = state::show_hint(&self.rules, &self.state);
    }

    pub fn pick(&mut self, color: u8) {
        let before = self.state.best.clone();
        self.state = state::pick(&self.rules, &self.state, color);
        self.save_best(&before);
    }

    pub fn pick_at(&mut self, cell: Cell) {
        let before = self.state.best.clone();
        self.state = state::pick_at(&self.rules, &self.state, cell);
        self.save_best(&before);
    }

    fn save_best(&self, before: &BTreeMap<usize, u32>) {
        if self.state.best != *before {
            for (size, moves) in &self.state.best {
                storage::set(&best_key(*size), i64::from(*moves));
            }
        }
    }

    /// How many rows, and columns, the board has.
    fn lines(&self) -> usize {
        self.state.board.len().max(1)
    }

    /// The colors, the region and the win, for the board as it is now.
    fn view(&mut self) -> &mut View {
        if self.view.as_ref().is_none_or(|view| view.board != self.state.board) {
            let board = &self.state.board;
            let colors = board
                .iter()
                .enumerate()
                .map(|(row, squares)| (0..squares.len()).map(|col| (self.rules.color_at)(board, Cell { col, row })).collect())
                .collect();
            let mut region = Vec::new();
            let mut inside = HashSet::new();
            for cell in (self.rules.region)(board) {
                if state::is_on_board(board, cell) && inside.insert(cell) {
                    region.push(cell);
                }
            }
            self.view = Some(View {
                board: board.clone(),
                colors,
                region,
                inside,
                current: (self.rules.color_at)(board, CORNER),
                is_won: (self.rules.is_one_color)(board),
                after: HashMap::new(),
            });
        }
        self.view.as_mut().expect("just made")
    }

    fn size_after(&mut self, color: u8) -> usize {
        let rules = self.rules;
        let view = self.view();
        *view.after.entry(color).or_insert_with(|| (rules.region_size_after)(&view.board, color))
    }

    fn limit(&self) -> u32 {
        state::move_limit(self.state.size)
    }

    fn left(&self) -> u32 {
        (self.rules.moves_left)(self.state.moves, self.limit())
    }

    fn is_lost(&mut self) -> bool {
        !self.view().is_won && self.left() == 0
    }

    pub fn is_over(&mut self) -> bool {
        self.view().is_won || self.is_lost()
    }

    fn result_shows(&mut self) -> bool {
        self.is_over() && self.over_for > 0.5
    }

    fn clamp(&self, cell: Cell) -> Cell {
        let last = self.lines() - 1;
        Cell { col: cell.col.min(last), row: cell.row.min(last) }
    }

    /// The square pointed at. A new game can be smaller, so it stays on the board.
    fn pointed_cell(&self) -> Option<Cell> {
        match self.pointer {
            Some(Pointer::Square { cell, .. }) => Some(self.clamp(cell)),
            _ => None,
        }
    }

    /// Where the keyboard's cursor is, if it's on the board.
    fn cursor(&self) -> Option<Cell> {
        match self.pointer {
            Some(Pointer::Square { cell, keyboard: true }) => Some(self.clamp(cell)),
            _ => None,
        }
    }

    /// The color pointed at, on the board or among the buttons.
    fn pointed(&mut self) -> Option<u8> {
        if self.is_over() {
            return None;
        }
        match self.pointer? {
            Pointer::Square { cell, .. } => {
                let cell = self.clamp(cell);
                self.view().colors.get(cell.row).and_then(|row| row.get(cell.col)).copied()
            }
            Pointer::Color(color) => Some(color),
        }
    }

    /// The line under the board: what is going on, or what a pick would do.
    pub fn readout(&mut self) -> String {
        let total = self.lines() * self.lines();
        let (count, current, is_won) = {
            let view = self.view();
            (view.region.len(), view.current, view.is_won)
        };
        let region_text = format!("Your region has {count} of {total} squares.");
        let pointed = self.pointed();
        let last = self.state.last;
        if is_won {
            return format!("The whole board is {}, after {}.", color_name(current), ui::count(self.state.moves as usize, "move"));
        }
        if self.is_lost() {
            return format!("No moves left. {region_text}");
        }
        if let Some(color) = pointed {
            if color == current && last.is_none_or(|last| last.color != current) {
                return format!("{} is your color already. Pick another one.", capital_name(color));
            }
            if color != current {
                let after = self.size_after(color);
                return if after > count {
                    format!("{}: your region would grow to {after} of {total} squares (+{}).", capital_name(color), after - count)
                } else {
                    format!("{}: no squares would join your region.", capital_name(color))
                };
            }
        }
        if let Some(hint) = self.state.hint {
            return format!("Hint: {} grows your region the most, to {} squares.", color_name(hint), self.size_after(hint));
        }
        if let Some(last) = last {
            let joined = if last.gained > 0 { format!("{} joined.", ui::count(last.gained as usize, "square")) } else { "no squares joined.".to_owned() };
            return format!("{}: {joined} {region_text}", capital_name(last.color));
        }
        format!("Fill the board with one color in {} moves. {region_text}", self.limit())
    }

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (color, key) in [Key::Num1, Key::Num2, Key::Num3, Key::Num4, Key::Num5, Key::Num6].into_iter().enumerate() {
            if pressed(key) {
                self.pick(color as u8);
            }
        }
        for (key, (dx, dy)) in [(Key::ArrowLeft, (-1, 0)), (Key::ArrowRight, (1, 0)), (Key::ArrowUp, (0, -1)), (Key::ArrowDown, (0, 1))] {
            if pressed(key) {
                let to = match self.cursor() {
                    Some(cell) => self.clamp(Cell { col: cell.col.saturating_add_signed(dx), row: cell.row.saturating_add_signed(dy) }),
                    None => CORNER,
                };
                self.pointer = Some(Pointer::Square { cell: to, keyboard: true });
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            match self.cursor() {
                Some(cell) => self.pick_at(cell),
                None => self.pointer = Some(Pointer::Square { cell: CORNER, keyboard: true }),
            }
        }
        if pressed(Key::H) && !self.is_over() {
            self.hint();
        }
        if pressed(Key::R) && self.state.moves > 0 {
            self.restart();
        }
        if pressed(Key::N) {
            self.new_game(self.state.size);
        }
    }

    /// Moves every square toward its new look, a diagonal at a time. Returns
    /// whether anything is still changing.
    fn animate(&mut self, seconds: f32) -> bool {
        let (colors, inside) = {
            let view = self.view();
            (view.colors.clone(), view.inside.clone())
        };
        let same_shape = self.squares.len() == colors.len() && self.squares.iter().zip(&colors).all(|(squares, row)| squares.len() == row.len());
        if !same_shape {
            self.squares = colors
                .iter()
                .enumerate()
                .map(|(row, line)| line.iter().enumerate().map(|(col, &color)| Square::new(color, inside.contains(&Cell { col, row }))).collect())
                .collect();
        }
        let mut moving = false;
        for (row, line) in colors.iter().enumerate() {
            for (col, &color) in line.iter().enumerate() {
                let square = &mut self.squares[row][col];
                square.change(color, inside.contains(&Cell { col, row }), (col + row) as f32 * WAVE_SECONDS);
                square.age += seconds;
                moving |= square.age < FADE_SECONDS;
            }
        }
        let over = self.is_over();
        let hint = if over { None } else { self.state.hint };
        if hint != self.shown_hint {
            self.shown_hint = hint;
            self.hint_for = 0.0;
        }
        self.hint_for += seconds;
        self.over_for = if over { self.over_for + seconds } else { 0.0 };
        moving || (hint.is_some() && self.hint_for < HOPS * HOP_SECONDS) || (over && self.over_for < 0.6)
    }

    fn square_rect(&self, cell: Cell) -> Rect {
        let size = self.board_rect.width() / self.lines() as f32;
        Rect::from_min_size(self.board_rect.min + vec2(cell.col as f32 * size, cell.row as f32 * size), vec2(size, size))
    }

    fn draw_board(&self, painter: &Painter, region: &[Cell], cursor: Option<Cell>) {
        let size = self.board_rect.width() / self.lines() as f32;
        for (row, squares) in self.squares.iter().enumerate() {
            for (col, square) in squares.iter().enumerate() {
                let place = self.square_rect(Cell { col, row });
                let (fill, ink, joined) = square.now();
                let scale = TILE + (1.0 - TILE) * joined;
                // A little more than its place once in the region, so neighbors meet without a seam.
                let tile = Rect::from_center_size(place.center(), place.size() * scale).expand(0.5 * joined);
                painter.rect_filled(tile, 0.16 * size * (1.0 - joined), fill);
                if let Some(shape) = shape_of(square.color) {
                    let mark = Rect::from_center_size(place.center(), vec2(size * MARK, size * MARK));
                    ui::symbol(painter, shape, mix(fill, ink, 1.0 - (1.0 - REGION_MARK) * joined), mark);
                }
            }
        }
        self.draw_outline(painter, region);
        if let Some(cell) = cursor {
            let place = self.square_rect(cell).shrink(size * 0.06);
            painter.rect_stroke(place, 0.0, Stroke::new(5.0, Color32::from_rgba_unmultiplied(13, 22, 29, 217)), StrokeKind::Middle);
            let corners = [place.left_top(), place.right_top(), place.right_bottom(), place.left_bottom(), place.left_top()];
            painter.extend(Shape::dashed_line(&corners, Stroke::new(2.0, theme::WHITE), 4.0, 3.0));
        }
    }

    /// Where the region ends: a white line on a dark edge.
    fn draw_outline(&self, painter: &Painter, region: &[Cell]) {
        let inside: HashSet<Cell> = region.iter().copied().collect();
        let has = |col: Option<usize>, row: Option<usize>| match (col, row) {
            (Some(col), Some(row)) => inside.contains(&Cell { col, row }),
            _ => false,
        };
        // Unit edges along each line of the grid: across (by row line) and down (by column line).
        let mut across: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        let mut down: BTreeMap<usize, Vec<usize>> = BTreeMap::new();
        for &Cell { col, row } in region {
            if !has(Some(col), row.checked_sub(1)) {
                across.entry(row).or_default().push(col);
            }
            if !has(Some(col), Some(row + 1)) {
                across.entry(row + 1).or_default().push(col);
            }
            if !has(col.checked_sub(1), Some(row)) {
                down.entry(col).or_default().push(row);
            }
            if !has(Some(col + 1), Some(row)) {
                down.entry(col + 1).or_default().push(row);
            }
        }
        // Edges that meet in a line are drawn as one, so the dark edge doesn't darken where they join.
        let runs = |starts: &Vec<usize>| {
            let mut starts = starts.clone();
            starts.sort_unstable();
            let mut runs: Vec<(usize, usize)> = Vec::new();
            for start in starts {
                match runs.last_mut() {
                    Some(run) if run.1 == start => run.1 += 1,
                    _ => runs.push((start, start + 1)),
                }
            }
            runs
        };
        let size = self.board_rect.width() / self.lines() as f32;
        let at = |col: usize, row: usize| self.board_rect.min + vec2(col as f32 * size, row as f32 * size);
        for (width, color) in [(6.0, SHADE), (2.5, theme::WHITE)] {
            for (row, starts) in &across {
                for (from, to) in runs(starts) {
                    painter.rect_filled(Rect::from_min_max(at(from, *row), at(to, *row)).expand(width / 2.0), 0.0, color);
                }
            }
            for (col, starts) in &down {
                for (from, to) in runs(starts) {
                    painter.rect_filled(Rect::from_min_max(at(*col, from), at(*col, to)).expand(width / 2.0), 0.0, color);
                }
            }
        }
    }

    /// A button for every color. Keys 1 to 6 do the same. Returns the color clicked.
    fn palette(&mut self, ui: &mut Ui, frame: Rect, y: f32) -> Option<u8> {
        let over = self.is_over();
        let current = self.view().current;
        let hint = if over { None } else { self.state.hint };
        let pointed = if self.pointed_cell().is_some() { self.pointed() } else { None };
        let gap = 6.0;
        let width = ((frame.width() - gap * f32::from(COLORS - 1)) / f32::from(COLORS)).min(72.0).floor();
        let left = frame.center().x - (width * f32::from(COLORS) + gap * f32::from(COLORS - 1)) / 2.0;
        let mut painter = ui.painter().clone();
        if over {
            painter.set_opacity(0.45);
        }
        let mut clicked = None;
        let mut hovered = None;
        self.palette_rects.clear();
        for color in 0..COLORS {
            let rect = Rect::from_min_size(pos2(left + f32::from(color) * (width + gap), y), vec2(width, PALETTE_HEIGHT));
            self.palette_rects.push(rect);
            let response = ui.interact(rect, ui.id().with(("pick", color)), if over { Sense::hover() } else { Sense::click() });
            if response.hovered() && !over {
                hovered = Some(color);
            }
            if response.clicked() {
                clicked = Some(color);
            }
            let hop = if Some(color) == hint && self.hint_for < HOPS * HOP_SECONDS {
                3.0 * (std::f32::consts::PI * (self.hint_for % HOP_SECONDS) / HOP_SECONDS).sin().powi(2)
            } else {
                0.0
            };
            let face = rect.translate(vec2(0.0, -hop));
            let is_current = color == current;
            let marked = !over && (Some(color) == hint || Some(color) == pointed || response.hovered());
            let edge = if marked { theme::ACCENT } else { theme::CONTROL_EDGE };
            let background = if is_current { theme::PAGE } else { theme::CONTROL };
            painter.rect_filled(face, 10.0, background);
            if is_current {
                ui::dashed_rect(&painter, face.shrink(0.5), 10.0, Stroke::new(1.0, edge), 3.0, 3.0);
            } else {
                painter.rect_stroke(face, 10.0, Stroke::new(1.0, edge), StrokeKind::Inside);
            }
            if Some(color) == hint {
                painter.rect_stroke(face, 10.0, Stroke::new(2.0, theme::ACCENT), StrokeKind::Outside);
            }
            let (fill, ink) = fill_of(color);
            let fade = if is_current { 0.35 } else { 1.0 };
            let swatch = Rect::from_center_size(face.center(), vec2(SWATCH, SWATCH));
            painter.rect_filled(swatch, 6.0, mix(background, fill, fade));
            if let Some(shape) = shape_of(color) {
                ui::symbol(&painter, shape, mix(background, ink, fade), swatch.shrink(2.0));
            }
            painter.text(pos2(face.right() - 5.0, face.bottom() - 3.0), Align2::RIGHT_BOTTOM, (color + 1).to_string(), ui::bold(11.0), theme::MUTED);
        }
        match hovered {
            Some(color) => self.pointer = Some(Pointer::Color(color)),
            None if matches!(self.pointer, Some(Pointer::Color(_))) => self.pointer = None,
            None => {}
        }
        clicked
    }
}

fn cell_at(board: Rect, lines: usize, pos: Pos2) -> Cell {
    let size = board.width() / lines as f32;
    let last = lines - 1;
    Cell { col: (((pos.x - board.left()) / size).max(0.0) as usize).min(last), row: (((pos.y - board.top()) / size).max(0.0) as usize).min(last) }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);
        self.handle_keys(ui);
        let moving = self.animate(seconds);

        // Sizes: the board is square, and gets the room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let side = (area.height() - 318.0).min(area.width() - 20.0).clamp(160.0, 560.0);
        let column = Rect::from_min_size(pos2(area.center().x - side / 2.0 - 10.0, area.top()), vec2(side + 20.0, area.height()));

        let best = self.state.best.get(&self.state.size).map_or("–".to_owned(), u32::to_string);
        let stats = [("Moves", self.state.moves.to_string()), ("Left", self.left().to_string()), ("Best", best)];
        let top = ui::header(ui, column, "Flood", &stats);
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), vec2(side, side));
        self.board_rect = board;
        ui::board_frame(ui.painter(), board);
        let frame = board.expand(10.0);
        let mut action: Option<Action> = None;

        // The mouse on the board.
        let lines = self.lines();
        let response = ui.interact(board, ui.id().with("board"), Sense::click());
        let moved = ui.input(|input| input.pointer.delta() != Vec2::ZERO);
        let keyboard = matches!(self.pointer, Some(Pointer::Square { keyboard: true, .. }));
        match response.hover_pos() {
            Some(pos) if moved || !keyboard => self.pointer = Some(Pointer::Square { cell: cell_at(board, lines, pos), keyboard: false }),
            None if matches!(self.pointer, Some(Pointer::Square { keyboard: false, .. })) => self.pointer = None,
            _ => {}
        }
        if response.clicked()
            && let Some(pos) = response.interact_pointer_pos()
        {
            let cell = cell_at(board, lines, pos);
            action = Some(Box::new(move |app: &mut App| app.pick_at(cell)));
        }

        // The squares.
        let over = self.is_over();
        let region = self.view().region.clone();
        let cursor = if over { None } else { self.cursor() };
        self.draw_board(&ui.painter().with_clip_rect(frame.expand(4.0)), &region, cursor);

        // The line under the board, the colors and the controls.
        let palette_y = frame.bottom() + 64.0;
        if let Some(color) = self.palette(ui, frame, palette_y) {
            action = Some(Box::new(move |app: &mut App| app.pick(color)));
        }
        let readout = self.readout();
        ui::wrapped(ui.painter(), pos2(frame.left(), frame.bottom() + 12.0), &readout, ui::regular(16.0), theme::MUTED, frame.width());
        let sizes_row = Rect::from_min_size(pos2(frame.left(), palette_y + PALETTE_HEIGHT + 14.0), vec2(frame.width(), 40.0));
        let actions_row = sizes_row.translate(vec2(0.0, 52.0));
        let size_now = self.state.size;
        let moves = self.state.moves;
        ui.scope_builder(UiBuilder::new().max_rect(sizes_row).layout(Layout::left_to_right(Align::Center)), |ui| {
            let selected = SIZES.iter().position(|&size| size == size_now);
            if let Some(index) = ui::choice_row(ui, "Size", &SIZE_NAMES, selected, true) {
                let size = SIZES[index];
                action = Some(Box::new(move |app: &mut App| app.new_game(size)));
            }
        });
        ui.scope_builder(UiBuilder::new().max_rect(actions_row).layout(Layout::left_to_right(Align::Center)), |ui| {
            if ui::button(ui, "Hint", Look::Plain, !over).clicked() {
                action = Some(Box::new(App::hint));
            }
            if ui::button(ui, "Restart", Look::Plain, moves > 0).clicked() {
                action = Some(Box::new(App::restart));
            }
            if ui::button(ui, "New game", Look::Plain, true).clicked() {
                action = Some(Box::new(move |app: &mut App| app.new_game(size_now)));
            }
        });

        // The end of the game.
        if self.result_shows() {
            let (is_won, current, count) = {
                let view = self.view();
                (view.is_won, view.current, view.region.len())
            };
            if is_won {
                let lines = [format!("The whole board is {}.", color_name(current))];
                let badge = self.state.is_record.then_some("New best");
                let unit = if moves == 1 { "move" } else { "moves" };
                let panel = ui::Panel {
                    title: "Flooded!",
                    lines: &lines,
                    score: Some(moves.to_string()),
                    unit: Some(unit),
                    badge,
                    buttons: &["New game"],
                    ..ui::Panel::default()
                };
                if ui::result_panel_with(ui, board, &panel).clicked.is_some() {
                    action = Some(Box::new(move |app: &mut App| app.new_game(size_now)));
                }
            } else {
                let lines = [format!("{} still to flood.", ui::count(lines * lines - count, "square"))];
                let panel = ui::Panel { title: "Out of moves", lines: &lines, buttons: &["Try again", "New game"], primary: 1, ..ui::Panel::default() };
                match ui::result_panel_with(ui, board, &panel).clicked {
                    Some(0) => action = Some(Box::new(App::restart)),
                    Some(_) => action = Some(Box::new(move |app: &mut App| app.new_game(size_now))),
                    None => {}
                }
            }
        }

        if let Some(action) = action {
            action(self);
            ui.ctx().request_repaint();
        }
        if moving {
            ui.ctx().request_repaint();
        }
    }
}
