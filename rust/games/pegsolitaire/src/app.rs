//! Peg Solitaire on the screen: the board, the numbers, the buttons and the animations.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::HashMap;

use kit::egui::epaint::{CornerRadius, Mesh, Shadow};
use kit::egui::{Align, Color32, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use kit::ui::{self, Look};
use kit::{storage, theme};

use crate::model::{Board, CENTER, Cell, GameState, SIZE};
use crate::{Rules, state};

const BEST_KEY: &str = "pegsolitaire.best";
/// How far a peg has to move under the mouse before it counts as dragged.
const DRAG_START: f32 = 6.0;

// The board's own colors, the same as in the web version.
const PLATE: Color32 = Color32::from_rgb(33, 53, 71);
pub(crate) const HOLE: Color32 = Color32::from_rgb(11, 21, 29);
/// The peg's shine, from the bright spot near its top left to its far edge.
const SHINE: [(f32, [u8; 3]); 5] = [(0.0, [255, 210, 206]), (0.07, [255, 210, 206]), (0.2, [255, 139, 131]), (0.46, [238, 90, 82]), (1.0, [181, 48, 42])];

// Sizes, as parts of one square of the board.
const HOLE_RADIUS: f32 = 0.22;
const PEG_RADIUS: f32 = 0.36;
const CENTER_RING: f32 = HOLE_RADIUS * 1.52;
const TARGET_RING: f32 = HOLE_RADIUS * 1.68;
const TARGET_DOT: f32 = 0.089;

// Scales of a peg: picked, and while it's dragged.
const PICKED: f32 = 1.12;
const DRAGGED: f32 = 1.22;

// How long things take, in seconds.
const HOP: f32 = 0.3;
const DROP: f32 = 0.16;
const GONE_DELAY: f32 = 0.09;
const GONE: f32 = 0.26;
const BACK: f32 = 0.24;
const PULSE: f32 = 0.9;
const GROW: f32 = 0.12;

/// Something a button asks for, done once the frame is drawn.
type Action = Box<dyn FnOnce(&mut App)>;

fn load_best() -> Option<usize> {
    storage::get(BEST_KEY).filter(|best| *best > 0).map(|best| best as usize)
}

fn name(cell: Cell) -> String {
    format!("row {}, column {}", cell.row + 1, cell.col + 1)
}

/// The color of a peg at t, from its bright spot (0) to its far edge (1).
fn shine(t: f32) -> Color32 {
    let color = |[r, g, b]: [u8; 3]| Color32::from_rgb(r, g, b);
    for pair in SHINE.windows(2) {
        let ((start, low), (end, high)) = (pair[0], pair[1]);
        if t <= end {
            let along = if end > start { (t - start) / (end - start) } else { 1.0 };
            return theme::mix(color(low), color(high), along);
        }
    }
    color(SHINE[4].1)
}

/// A peg seen from above: a red ball lit from the top left.
fn face_mesh(center: Pos2, radius: f32, opacity: f32) -> Mesh {
    let spot = center + vec2(-0.32, -0.4) * radius;
    let far = radius * 2.0 * 0.66f32.hypot(0.7);
    let color = |pos: Pos2| shine((pos - spot).length() / far).gamma_multiply(opacity);
    const RINGS: u32 = 10;
    const SEGMENTS: u32 = 48;
    let mut mesh = Mesh::default();
    mesh.colored_vertex(center, color(center));
    for ring in 1..=RINGS {
        for segment in 0..SEGMENTS {
            let angle = std::f32::consts::TAU * segment as f32 / SEGMENTS as f32;
            let pos = center + vec2(angle.cos(), angle.sin()) * radius * ring as f32 / RINGS as f32;
            mesh.colored_vertex(pos, color(pos));
        }
    }
    let at = |ring: u32, segment: u32| 1 + (ring - 1) * SEGMENTS + segment % SEGMENTS;
    for segment in 0..SEGMENTS {
        mesh.add_triangle(0, at(1, segment), at(1, segment + 1));
        for ring in 1..RINGS {
            mesh.add_triangle(at(ring, segment), at(ring + 1, segment), at(ring + 1, segment + 1));
            mesh.add_triangle(at(ring, segment), at(ring + 1, segment + 1), at(ring, segment + 1));
        }
    }
    mesh
}

/// A peg with its shadow. ring is the white ring of a picked peg; cross marks
/// the peg a jump would take; a lifted peg casts a longer shadow.
#[allow(clippy::too_many_arguments)]
fn draw_peg(painter: &Painter, center: Pos2, diameter: f32, opacity: f32, ring: bool, cross: bool, lifted: bool) {
    let opacity = if cross { opacity * 0.6 } else { opacity };
    if opacity <= 0.0 || diameter <= 0.0 {
        return;
    }
    let radius = diameter / 2.0;
    let (drop, blur) = if lifted { (8, 10) } else { (3, 4) };
    let shadow = Shadow { offset: [0, drop], blur, spread: 0, color: Color32::from_black_alpha((128.0 * opacity) as u8) };
    painter.add(shadow.as_shape(Rect::from_center_size(center, Vec2::splat(diameter)), radius.min(255.0) as u8));
    painter.add(Shape::mesh(face_mesh(center, radius, opacity)));
    // Smooths the edge, which the mesh leaves jagged.
    painter.circle_stroke(center, radius - 0.5, Stroke::new(1.0, shine(1.0).gamma_multiply(opacity)));
    let white = theme::WHITE.gamma_multiply(opacity);
    if ring {
        painter.circle_stroke(center, radius + 1.5, Stroke::new(3.0, white));
    }
    if cross {
        let unit = diameter / 24.0;
        let width = (3.25 * unit).max(2.0);
        let corner = center - Vec2::splat(radius);
        for (start, end) in [((7.5, 7.5), (16.5, 16.5)), ((16.5, 7.5), (7.5, 16.5))] {
            let a = corner + vec2(start.0, start.1) * unit;
            let b = corner + vec2(end.0, end.1) * unit;
            painter.line_segment([a, b], Stroke::new(width, white));
            for point in [a, b] {
                painter.circle_filled(point, width / 2.0, white);
            }
        }
    }
}

fn distance(a: Cell, b: Cell) -> i32 {
    (a.col - b.col).abs() + (a.row - b.row).abs()
}

fn farthest_from(cell: Cell, cells: &[Cell]) -> Cell {
    let mut far = cells[0];
    for each in &cells[1..] {
        if distance(*each, cell) > distance(far, cell) {
            far = *each;
        }
    }
    far
}

/// The mouse button, while it is down on the board.
struct Press {
    cell: Cell,
    pos: Pos2,
    /// Whether it went down on a peg, which it can then drag.
    on_peg: bool,
    is_dragging: bool,
}

struct Drag {
    start: Cell,
    offset: Vec2,
    /// The cell under the mouse.
    over: Option<Cell>,
}

/// What changed from one board to the next, so it can be animated.
struct Change {
    /// A peg that moved, from and to: forward by a jump, or back by undo.
    moved: Option<(Cell, Cell)>,
    /// The peg a jump took off.
    taken: Option<Cell>,
    /// Pegs that came back by undo or restart, other than one that moved.
    returned: Vec<Cell>,
    /// Whether the peg that moved was dragged there, so it drops instead of hopping.
    dropped: bool,
}

fn change_between(rules: &Rules, before: &Board, after: &Board, dropped: Option<(Cell, Cell)>) -> Change {
    let added: Vec<Cell> = state::grid().filter(|cell| !(rules.peg_at)(before, *cell) && (rules.peg_at)(after, *cell)).collect();
    let removed: Vec<Cell> = state::grid().filter(|cell| (rules.peg_at)(before, *cell) && !(rules.peg_at)(after, *cell)).collect();
    if added.len() == 1 && (1..=2).contains(&removed.len()) {
        // A jump: the peg that moved is the one farther away.
        let to = added[0];
        let from = farthest_from(to, &removed);
        let taken = removed.iter().copied().find(|cell| *cell != from);
        return Change { moved: Some((from, to)), taken, returned: Vec::new(), dropped: dropped == Some((from, to)) };
    }
    if removed.len() == 1 && added.len() == 2 {
        // An undo: the peg flies back, and the one it took reappears.
        let from = removed[0];
        let to = farthest_from(from, &added);
        let returned = added.into_iter().filter(|cell| *cell != to).collect();
        return Change { moved: Some((from, to)), taken: None, returned, dropped: false };
    }
    Change { moved: None, taken: None, returned: added, dropped: false }
}

fn cell_at(board: Rect, pos: Pos2) -> Option<Cell> {
    let size = board.width() / SIZE as f32;
    let cell = Cell { col: ((pos.x - board.left()) / size).floor() as i32, row: ((pos.y - board.top()) / size).floor() as i32 };
    state::is_in_grid(cell).then_some(cell)
}

pub struct App {
    rules: Rules,
    state: GameState,
    /// The cell the mouse is over, or the keyboard cursor when keyboard is true.
    pointer: Option<Cell>,
    keyboard: bool,
    press: Option<Press>,
    drag: Option<Drag>,
    /// The last jump made by dragging, until its landing is animated.
    dropped: Option<(Cell, Cell)>,
    /// The board the animations started from, and what changed since.
    shown: Board,
    change: Option<Change>,
    change_age: f32,
    /// How big each peg is drawn: picked ones grow a little.
    scales: HashMap<Cell, f32>,
    clock: f32,
    over_for: f32,
    board_rect: Rect,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let state = state::start_game(&rules, load_best());
        let shown = state::current_board(&state).clone();
        App {
            rules,
            state,
            pointer: None,
            keyboard: false,
            press: None,
            drag: None,
            dropped: None,
            shown,
            change: None,
            change_age: 0.0,
            scales: HashMap::new(),
            clock: 0.0,
            over_for: 0.0,
            board_rect: Rect::NOTHING,
        }
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// The middle of a cell on the screen.
    pub fn cell_center(&self, cell: Cell) -> Pos2 {
        let size = self.board_rect.width() / SIZE as f32;
        self.board_rect.min + vec2((cell.col as f32 + 0.5) * size, (cell.row as f32 + 0.5) * size)
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    fn board(&self) -> &Board {
        state::current_board(&self.state)
    }

    fn jumps(&self) -> usize {
        self.state.history.len() - 1
    }

    // Actions

    fn set_state(&mut self, state: GameState) {
        let before = self.state.best;
        self.state = state;
        if self.state.best != before
            && let Some(best) = self.state.best
        {
            storage::set(BEST_KEY, best as i64);
        }
    }

    pub fn pick(&mut self, cell: Cell) {
        self.set_state(state::pick(&self.rules, &self.state, cell));
    }

    pub fn jump(&mut self, from: Cell, to: Cell) {
        if let Some(next) = state::try_jump(&self.rules, &self.state, from, to) {
            self.set_state(next);
        }
    }

    fn let_go(&mut self) {
        self.state = state::let_go(&self.state);
    }

    fn undo(&mut self) {
        self.state = state::undo(&self.rules, &self.state);
    }

    fn restart(&mut self) {
        self.state = state::restart(&self.state);
    }

    // What the game looks like now

    pub fn is_over(&self) -> bool {
        !(self.rules.any_jump_left)(self.board())
    }

    fn result_shown(&self) -> bool {
        self.is_over() && self.over_for > 0.5
    }

    fn has_peg(&self, cell: Cell) -> bool {
        state::is_in_grid(cell) && (self.rules.peg_at)(self.board(), cell)
    }

    /// The picked peg, while the game goes on.
    fn active(&self) -> Option<Cell> {
        if self.is_over() { None } else { self.state.picked }
    }

    fn cursor(&self) -> Option<Cell> {
        if self.keyboard { self.pointer } else { None }
    }

    /// The hole pointed at, by the mouse, a drag or the keyboard.
    fn aim(&self) -> Option<Cell> {
        if self.is_over() {
            return None;
        }
        match &self.drag {
            Some(drag) => drag.over,
            None => self.pointer,
        }
    }

    /// The peg a jump from active to aim would take.
    fn taken(&self, active: Option<Cell>, aim: Option<Cell>) -> Option<Cell> {
        let (active, aim) = (active?, aim?);
        if !(self.rules.can_jump)(self.board(), active, aim) {
            return None;
        }
        // Only the cell right in the middle, as on the web, where halfway
        // between cells three apart is no cell at all.
        let is_halfway = (active.col + aim.col) % 2 == 0 && (active.row + aim.row) % 2 == 0;
        let middle = (self.rules.middle_of)(active, aim);
        (is_halfway && self.has_peg(middle)).then_some(middle)
    }

    fn readout(&self, active: Option<Cell>, aim: Option<Cell>, taken: Option<Cell>, targets: &[Cell]) -> String {
        let cursor = self.cursor();
        if self.is_over() {
            return "No jumps left.".into();
        }
        if let (Some(_), Some(aim), Some(taken)) = (active, aim, taken) {
            return format!("Jump to {}, taking the peg in {}.", name(aim), name(taken));
        }
        if let Some(active) = active {
            let how = if cursor.is_some() { "Move to a lit hole and press Enter." } else { "Click a lit hole, or drag the peg there." };
            if targets.is_empty() {
                return format!("Picked {}. No hole lights up for it.", name(active));
            }
            return format!("Picked {}. {how}", name(active));
        }
        if let Some(cursor) = cursor {
            let place = name(cursor);
            let place = place[..1].to_uppercase() + &place[1..];
            if self.has_peg(cursor) {
                return format!("{place}: a peg. Press Enter to pick it.");
            }
            return format!("{place}: an empty hole.");
        }
        "Jump a peg over a neighbor to take it off. Leave as few pegs as you can.".into()
    }

    // Input

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        let cursor = self.cursor();
        let active = self.active();
        for (key, (dc, dr)) in [(Key::ArrowLeft, (-1, 0)), (Key::ArrowRight, (1, 0)), (Key::ArrowUp, (0, -1)), (Key::ArrowDown, (0, 1))] {
            if pressed(key) {
                let start = cursor.or(active).unwrap_or(CENTER);
                let step = |cell: Cell| Cell { col: cell.col + dc, row: cell.row + dr };
                let mut to = if cursor.is_some() { step(start) } else { start };
                // Skip the corners, which have no holes.
                while state::is_in_grid(to) && !(self.rules.is_on_board)(to) {
                    to = step(to);
                }
                self.pointer = Some(if state::is_in_grid(to) { to } else { start });
                self.keyboard = true;
                return;
            }
        }
        if pressed(Key::Enter) || pressed(Key::Space) {
            match cursor {
                Some(cell) => self.pick(cell),
                None => {
                    self.pointer = Some(active.unwrap_or(CENTER));
                    self.keyboard = true;
                }
            }
        }
        if pressed(Key::Escape) {
            self.let_go();
        }
        if ui.input_mut(|input| input.consume_key(Modifiers::COMMAND, Key::Z)) {
            self.undo();
        }
    }

    fn handle_mouse(&mut self, ui: &Ui, board: Rect) {
        let (pressed, released, down, latest, hover, moved) = ui.input(|input| {
            let pointer = &input.pointer;
            (pointer.primary_pressed(), pointer.primary_released(), pointer.primary_down(), pointer.latest_pos(), pointer.hover_pos(), pointer.delta() != Vec2::ZERO)
        });
        match hover.and_then(|pos| cell_at(board, pos)) {
            Some(cell) if moved || !self.keyboard => {
                self.pointer = Some(cell);
                self.keyboard = false;
            }
            None if !self.keyboard => self.pointer = None,
            _ => {}
        }
        if pressed
            && !self.result_shown()
            && let Some(pos) = latest
            && let Some(cell) = cell_at(board, pos)
        {
            let on_peg = !self.is_over() && self.has_peg(cell);
            self.press = Some(Press { cell, pos, on_peg, is_dragging: false });
            self.pointer = Some(cell);
            self.keyboard = false;
        }
        if (down || released)
            && let (Some(press), Some(pos)) = (&mut self.press, latest)
            && press.on_peg
        {
            let offset = pos - press.pos;
            if press.is_dragging || offset.length() >= DRAG_START {
                let start = press.cell;
                let starting = !press.is_dragging;
                press.is_dragging = true;
                if starting {
                    self.pick(start);
                }
                self.drag = Some(Drag { start, offset, over: cell_at(board, pos) });
            }
        }
        if released && let Some(press) = self.press.take() {
            let cell = latest.and_then(|pos| cell_at(board, pos));
            if press.is_dragging {
                self.drag = None;
                if let Some(cell) = cell
                    && cell != press.cell
                {
                    self.dropped = Some((press.cell, cell));
                    self.jump(press.cell, cell);
                }
            } else if cell == Some(press.cell) {
                self.pick(press.cell);
            }
        }
    }

    // Animation

    /// Notices a new board and moves the animations on. Returns whether
    /// anything is still moving.
    fn animate(&mut self, seconds: f32) -> bool {
        self.clock += seconds;
        if *self.board() != self.shown {
            let board = self.board().clone();
            self.change = Some(change_between(&self.rules, &self.shown, &board, self.dropped.take()));
            self.change_age = 0.0;
            self.shown = board;
        } else {
            self.change_age += seconds;
        }
        let active = self.active();
        let mut moving = self.change.is_some() && self.change_age < GONE_DELAY + GONE;
        let mut scales = HashMap::new();
        for cell in state::grid() {
            if self.has_peg(cell) {
                let target = if Some(cell) == active { PICKED } else { 1.0 };
                let now = self.scales.get(&cell).copied().unwrap_or(target);
                let step = seconds * (PICKED - 1.0) / GROW;
                let next = if now < target { (now + step).min(target) } else { (now - step).max(target) };
                moving |= next != target;
                scales.insert(cell, next);
            }
        }
        self.scales = scales;
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };
        moving || (self.is_over() && self.over_for < 0.6)
    }

    /// How the peg at cell is drawn right now: its offset from its hole in
    /// squares, its scale and its opacity.
    fn motion(&self, cell: Cell) -> (Vec2, f32, f32) {
        let scale = self.scales.get(&cell).copied().unwrap_or(1.0);
        let age = self.change_age;
        if let Some(change) = &self.change {
            if let Some((from, to)) = change.moved
                && to == cell
            {
                if change.dropped && age < DROP {
                    return (Vec2::ZERO, DRAGGED + (scale - DRAGGED) * theme::ease_out(age / DROP), 1.0);
                }
                if !change.dropped && age < HOP {
                    let t = age / HOP;
                    let along = 1.0 - theme::ease_in_out(t);
                    let bump = (std::f32::consts::PI * t).sin();
                    let offset = vec2((from.col - cell.col) as f32, (from.row - cell.row) as f32) * along;
                    return (offset, scale + (1.3 - scale) * bump, 1.0);
                }
            }
            if change.returned.contains(&cell) && age < BACK {
                let t = theme::ease_out(age / BACK);
                return (Vec2::ZERO, scale * (0.4 + 0.6 * t), t);
            }
        }
        (Vec2::ZERO, scale, 1.0)
    }

    fn is_moving(&self, cell: Cell) -> bool {
        match &self.change {
            Some(Change { moved: Some((_, to)), dropped, .. }) if *to == cell => self.change_age < if *dropped { DROP } else { HOP },
            _ => false,
        }
    }

    // Drawing

    #[allow(clippy::too_many_arguments)]
    fn draw_board(&self, painter: &Painter, board: Rect, active: Option<Cell>, aim: Option<Cell>, taken: Option<Cell>, targets: &[Cell]) {
        let size = board.width() / SIZE as f32;
        let square = |cell: Cell| Rect::from_min_size(board.min + vec2(cell.col as f32, cell.row as f32) * size, Vec2::splat(size));
        let holes: Vec<Cell> = state::grid().filter(|cell| (self.rules.is_on_board)(*cell)).collect();

        // The plate the holes are drilled in: its squares join up into a cross,
        // with round corners on the outside.
        let radius = (size * 0.28).round().min(255.0) as u8;
        for &cell in &holes {
            let is_open = |dc: i32, dr: i32| {
                !holes.contains(&Cell { col: cell.col + dc, row: cell.row }) && !holes.contains(&Cell { col: cell.col, row: cell.row + dr })
            };
            let round = |dc, dr| if is_open(dc, dr) { radius } else { 0 };
            let corners = CornerRadius { nw: round(-1, -1), ne: round(1, -1), sw: round(-1, 1), se: round(1, 1) };
            painter.rect_filled(square(cell), corners, PLATE);
        }

        let pulse = (self.clock / PULSE) % 2.0;
        let grow = 1.0 + 0.12 * theme::ease_in_out(if pulse <= 1.0 { pulse } else { 2.0 - pulse });
        for &cell in &holes {
            let center = square(cell).center();
            painter.circle_filled(center + vec2(0.0, 1.0), size * HOLE_RADIUS, theme::mix(PLATE, theme::WHITE, 0.09));
            painter.circle_filled(center, size * HOLE_RADIUS, HOLE);
            if cell == CENTER {
                // The best place for the last peg.
                painter.circle_stroke(center, size * CENTER_RING - 1.0, Stroke::new(2.0, theme::mix(PLATE, theme::YELLOW, 0.6)));
            }
            if targets.contains(&cell) {
                if Some(cell) == aim {
                    painter.circle_stroke(center, size * TARGET_RING - 1.5, Stroke::new(3.0, theme::WHITE));
                    painter.circle_filled(center, size * TARGET_DOT, theme::WHITE);
                } else {
                    // Dashes 2.04 line widths long, gaps 1.36: 60% of each 3.4-width step.
                    ui::dashed_circle(painter, center, size * TARGET_RING * grow - 1.5, Stroke::new(3.0, theme::GREEN), 6.12, 4.08, false);
                    painter.circle_filled(center, size * TARGET_DOT * grow, theme::GREEN);
                }
            }
        }

        // The pegs: the ones that stay put first, then the ones on top.
        let dragged = self.drag.as_ref().map(|drag| drag.start);
        let peg = |cell: Cell, picked: bool| {
            let (offset, scale, opacity) = self.motion(cell);
            let center = square(cell).center() + offset * size;
            draw_peg(painter, center, size * PEG_RADIUS * 2.0 * scale, opacity, picked, Some(cell) == taken, picked);
        };
        let mut on_top = Vec::new();
        for cell in state::grid() {
            if !self.has_peg(cell) || Some(cell) == dragged {
                continue;
            }
            if Some(cell) == active || self.is_moving(cell) {
                on_top.push(cell);
            } else {
                peg(cell, false);
            }
        }
        if let Some(Change { taken: Some(gone), .. }) = &self.change
            && self.change_age < GONE_DELAY + GONE
        {
            // The peg a jump took, fading out where it was.
            let t = theme::ease_in((self.change_age - GONE_DELAY) / GONE);
            draw_peg(painter, square(*gone).center(), size * PEG_RADIUS * 2.0 * (1.0 - 0.7 * t), 1.0 - t, false, false, false);
        }
        on_top.sort_by_key(|cell| self.is_moving(*cell));
        for cell in on_top {
            peg(cell, Some(cell) == active);
        }

        if let Some(cursor) = self.cursor() {
            let box_ = square(cursor).shrink(2.0);
            ui::outline(painter, box_.expand(3.0), box_.width() * 0.24 + 3.0, 3.0, theme::WHITE);
        }

        if let Some(drag) = &self.drag
            && self.has_peg(drag.start)
        {
            draw_peg(painter, square(drag.start).center() + drag.offset, size * PEG_RADIUS * 2.0 * DRAGGED, 1.0, true, false, true);
        }
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);

        // Sizes: the board is square, and gets the room the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let side = ((area.height() - 214.0).min(area.width() - 20.0).clamp(140.0, 560.0) / SIZE as f32).floor() * SIZE as f32;
        let column = Rect::from_min_size(pos2(area.center().x - side / 2.0 - 10.0, area.top()), vec2(side + 20.0, area.height()));
        let top = column.top() + 66.0;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), vec2(side, side));
        self.board_rect = board;
        let frame = board.expand(10.0);

        self.handle_keys(ui);
        ui.interact(board, ui.id().with("board"), Sense::click_and_drag());
        self.handle_mouse(ui, board);
        let moving = self.animate(seconds);

        let pegs = (self.rules.pegs_left)(self.board());
        let best = self.state.best.map_or("–".to_owned(), |best| best.to_string());
        let stats = [("Pegs", pegs.to_string()), ("Jumps", self.jumps().to_string()), ("Best", best)];
        ui::header(ui, column, "Peg Solitaire", &stats);
        ui::board_frame(ui.painter(), board);

        let active = self.active();
        let aim = self.aim();
        let targets = active.map(|cell| (self.rules.jumps_from)(self.board(), cell)).unwrap_or_default();
        let taken = self.taken(active, aim);
        let painter = ui.painter().with_clip_rect(frame.expand(40.0));
        self.draw_board(&painter, board, active, aim, taken, &targets);

        // The line under the board, and the controls.
        let readout = self.readout(active, aim, taken, &targets);
        ui::wrapped(ui.painter(), pos2(frame.left(), frame.bottom() + 12.0), &readout, ui::regular(16.0), theme::MUTED, frame.width());
        let row = Rect::from_min_size(pos2(frame.left(), frame.bottom() + 72.0), vec2(frame.width(), 40.0));
        let mut action: Option<Action> = None;
        let has_jumps = self.jumps() > 0;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if ui::button(ui, "Restart", Look::Plain, has_jumps).clicked() {
                action = Some(Box::new(App::restart));
            }
            if ui::button(ui, "Undo", Look::Plain, has_jumps).clicked() {
                action = Some(Box::new(App::undo));
            }
        });

        // The end of the game.
        if self.result_shown() {
            let in_center = (self.rules.peg_at)(self.board(), CENTER);
            let summary = match (pegs, in_center) {
                (1, true) => "The last peg is right in the center.",
                (1, false) => "One peg left. Next time, in the center?",
                _ => "No jumps left.",
            };
            let lines = [summary.to_owned()];
            let panel = ui::Panel {
                title: (self.rules.rating_for)(pegs, in_center),
                lines: &lines,
                score: Some(pegs.to_string()),
                unit: Some(if pegs == 1 { "peg left" } else { "pegs left" }),
                badge: self.state.is_record.then_some("New best"),
                buttons: &["Play again"],
                ..ui::Panel::default()
            };
            if ui::result_panel_with(ui, board, &panel).clicked.is_some() {
                action = Some(Box::new(App::restart));
            }
        }

        if let Some(action) = action {
            action(self);
        }
        if moving || !targets.is_empty() || self.drag.is_some() {
            ui.ctx().request_repaint();
        }
    }
}
