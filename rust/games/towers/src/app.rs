//! Towers on the screen: the board, the numbers, the buttons and the animations.
//! Every rule comes from self.rules, so this runs on a learner's functions too.

use std::collections::{BTreeMap, HashMap};

use kit::egui::epaint::{Mesh, PathStroke, Shadow};
use kit::egui::{Align, Align2, Color32, Key, Layout, Modifiers, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use kit::ui::{self, Look};
use kit::{storage, theme};

use crate::describe::describe_state;
use crate::model::{DEFAULT_SIZE, Event, GameState, SIZE_NAMES, SIZES, watch_seconds};
use crate::{Rules, state};

/// Best scores are kept under this key and the number of discs, such as towers.best.4.
const BEST_KEY: &str = "towers.best";
const SIZE_KEY: &str = "towers.size";
/// How far a disc has to move under the mouse before it counts as dragged.
const DRAG_START: f32 = 6.0;

/// The base at the bottom and the room at the top, as shares of the height.
const BASE: f32 = 0.09;
const TOP: f32 = 0.03;
/// The narrowest and widest disc, as shares of a peg's third of the width.
const NARROWEST: f32 = 0.30;
const WIDEST: f32 = 0.94;

// The board's own colors, the same as in the web version.
pub(crate) const BASE_TOP: Color32 = Color32::from_rgb(59, 85, 104);
const BASE_BOTTOM: Color32 = Color32::from_rgb(40, 60, 75);
/// The pole, lit from the left: its color from its left edge (0) to its right edge (1).
const POLE: [(f32, Color32); 3] =
    [(0.0, Color32::from_rgb(70, 96, 111)), (0.45, Color32::from_rgb(139, 163, 179)), (1.0, Color32::from_rgb(79, 106, 122))];
pub(crate) const POLE_MIDDLE: Color32 = Color32::from_rgb(139, 163, 179);
const KEY_INK: Color32 = Color32::from_rgb(157, 178, 194);
const BLOCKED_AIM: Color32 = Color32::from_rgb(255, 154, 148);

// How long things take when you play, in seconds. Watch sets its own.
const LIFT: f32 = 0.14;
const ACROSS: f32 = 0.2;
const DOWN: f32 = 0.16;
/// Rising under the mouse.
const SETTLE: f32 = 0.18;
/// Discs landing on the left peg when a game starts: each, and between two.
const DROP_IN: f32 = 0.28;
const DROP_IN_STEP: f32 = 0.045;
/// The arrows over the pegs a lifted disc may go to bob up and down.
const BOB: f32 = 0.65;
/// The panel at the end waits for the last move to settle.
const RESULT_DELAY: f32 = 0.5;

/// Something a button asks for, done once the frame is drawn.
type Action = Box<dyn FnOnce(&mut App)>;

fn load_best() -> BTreeMap<u32, u32> {
    let mut best = BTreeMap::new();
    for size in SIZES {
        if let Some(moves) = storage::get(&format!("{BEST_KEY}.{size}")).filter(|moves| (1..=i64::from(u32::MAX)).contains(moves)) {
            best.insert(size, moves as u32);
        }
    }
    best
}

fn save_best(best: &BTreeMap<u32, u32>) {
    for (size, moves) in best {
        storage::set(&format!("{BEST_KEY}.{size}"), i64::from(*moves));
    }
}

fn load_size() -> u32 {
    storage::get(SIZE_KEY).and_then(|size| SIZES.into_iter().find(|each| i64::from(*each) == size)).unwrap_or(DEFAULT_SIZE)
}

/// Fill and ink of a disc: red, yellow, blue, green, purple, and two mixes
/// for discs 6 and 7.
fn disc_colors(disc: u32) -> (Color32, Color32) {
    if disc == 0 {
        return (theme::WHITE_PIECE, theme::WHITE_PIECE_INK);
    }
    match (disc - 1) % 7 {
        5 => (theme::mix(theme::RED, theme::YELLOW, 0.5), theme::mix(theme::RED_INK, theme::YELLOW_INK, 0.45)),
        6 => (theme::mix(theme::BLUE, theme::GREEN, 0.55), theme::mix(theme::BLUE_INK, theme::GREEN_INK, 0.55)),
        index => theme::PIECES[index as usize],
    }
}

fn brighter(color: Color32) -> Color32 {
    let channel = |value: u8| (f32::from(value) * 1.1).round().min(255.0) as u8;
    Color32::from_rgba_premultiplied(channel(color.r()), channel(color.g()), channel(color.b()), color.a())
}

fn pole_color(t: f32) -> Color32 {
    for pair in POLE.windows(2) {
        let ((start, low), (end, high)) = (pair[0], pair[1]);
        if t <= end {
            return theme::mix(low, high, (t - start) / (end - start));
        }
    }
    POLE[2].1
}

/// The top and bottom of a stadium (a rect whose short sides are half circles) x from its left edge.
fn stadium_span(rect: Rect, x: f32) -> (f32, f32) {
    let r = rect.height() / 2.0;
    let from_end = x.min(rect.width() - x).clamp(0.0, r);
    let reach = (r * r - (r - from_end) * (r - from_end)).max(0.0).sqrt();
    (rect.center().y - reach, rect.center().y + reach)
}

/// The part of a stadium from upper below its top edge to lower above its
/// bottom edge, as a convex outline, clockwise.
fn stadium_band(rect: Rect, upper: f32, lower: f32) -> Vec<Pos2> {
    let r = rect.height() / 2.0;
    let steps = 20;
    let mut xs: Vec<f32> = (0..=steps).map(|step| r * (1.0 - (std::f32::consts::FRAC_PI_2 * step as f32 / steps as f32).cos())).collect();
    let right: Vec<f32> = xs.iter().rev().map(|x| rect.width() - x).collect();
    xs.extend(right);
    let spans: Vec<(f32, f32, f32)> = xs
        .iter()
        .map(|&x| {
            let (top, bottom) = stadium_span(rect, x);
            (rect.left() + x, top + upper, bottom - lower)
        })
        .filter(|(_, top, bottom)| bottom > top)
        .collect();
    let mut points: Vec<Pos2> = spans.iter().map(|&(x, top, _)| pos2(x, top)).collect();
    points.extend(spans.iter().rev().map(|&(x, _, bottom)| pos2(x, bottom)));
    points
}

/// A disc as the web draws it: a stadium of fill, lit along its top edge and
/// shaded along its bottom one, band pixels deep, with its number on it.
#[allow(clippy::too_many_arguments)]
fn draw_disc_shape(painter: &Painter, rect: Rect, disc: u32, band: f32, opacity: f32, bright: bool, font_size: f32) {
    let (fill, ink) = disc_colors(disc);
    let mut layers = [theme::mix(fill, Color32::BLACK, 0.2), theme::mix(fill, theme::WHITE, 0.3), fill, ink];
    if bright {
        layers = layers.map(brighter);
    }
    let [dark, light, fill, ink] = layers.map(|color| color.gamma_multiply(opacity));
    // Each layer covers the one before but for a band: dark shows at the
    // bottom, light at the top.
    for (color, upper, lower) in [(dark, 0.0, 0.0), (light, 0.0, band), (fill, band, band)] {
        let points = stadium_band(rect, upper, lower);
        if points.len() >= 3 {
            painter.add(Shape::convex_polygon(points, color, Stroke::NONE));
        }
    }
    painter.text(rect.center(), Align2::CENTER_CENTER, disc.to_string(), ui::bold(font_size), ink);
}

/// The base the pegs stand on: dark blue, lighter at the top, round corners.
fn draw_base(painter: &Painter, rect: Rect) {
    let shade = move |y: f32| theme::mix(BASE_TOP, BASE_BOTTOM, (y - rect.top()) / rect.height());
    let mut points = ui::rounded_points(rect, 6.0);
    points.pop();
    let mut mesh = Mesh::default();
    mesh.colored_vertex(rect.center(), shade(rect.center().y));
    for point in &points {
        mesh.colored_vertex(*point, shade(point.y));
    }
    let count = points.len() as u32;
    for index in 0..count {
        mesh.add_triangle(0, 1 + index, 1 + (index + 1) % count);
    }
    painter.add(Shape::mesh(mesh));
    // Smooths the edge, which the mesh leaves jagged.
    let mut edge = ui::rounded_points(rect.shrink(0.5), 5.5);
    edge.pop();
    painter.add(Shape::closed_line(edge, PathStroke::new_uv(1.0, move |_, point| shade(point.y))));
    let shine = theme::mix(BASE_TOP, theme::WHITE, 0.14);
    painter.line_segment([pos2(rect.left() + 6.0, rect.top() + 0.5), pos2(rect.right() - 6.0, rect.top() + 0.5)], Stroke::new(1.0, shine));
}

/// A pole, lit from the left, with a round top.
fn draw_pole(painter: &Painter, rect: Rect) {
    let r = rect.width() / 2.0;
    let top_at = |x: f32| rect.top() + r - (r * r - (x - r) * (x - r)).max(0.0).sqrt();
    let shares = [0.0, 0.08, 0.16, 0.25, 0.35, 0.45, 0.55, 0.65, 0.75, 0.84, 0.92, 1.0];
    let mut mesh = Mesh::default();
    for share in shares {
        let x = share * rect.width();
        let color = pole_color(share);
        mesh.colored_vertex(pos2(rect.left() + x, top_at(x)), color);
        mesh.colored_vertex(pos2(rect.left() + x, rect.bottom()), color);
    }
    for index in 0..shares.len() as u32 - 1 {
        let (a, b) = (index * 2, index * 2 + 2);
        mesh.add_triangle(a, a + 1, b + 1);
        mesh.add_triangle(a, b + 1, b);
    }
    painter.add(Shape::mesh(mesh));
    // Smooths the edge: just inside it, along the round top and down the sides.
    let inner = rect.shrink(0.5);
    let (ri, center) = (inner.width() / 2.0, pos2(inner.center().x, inner.top() + inner.width() / 2.0));
    let mut edge: Vec<Pos2> = (0..=12).map(|step| center + Vec2::angled(std::f32::consts::PI * (1.0 + step as f32 / 12.0)) * ri).collect();
    edge.push(pos2(inner.right(), rect.bottom()));
    edge.push(pos2(inner.left(), rect.bottom()));
    let left = rect.left();
    let width = rect.width();
    painter.add(Shape::closed_line(edge, PathStroke::new_uv(1.0, move |_, point| pole_color((point.x - left) / width))));
}

/// An arrow pointing down at a peg the lifted disc may go to, or a cross where it may not.
fn draw_mark(painter: &Painter, rect: Rect, can_go: bool, color: Color32) {
    let unit = rect.width() / 24.0;
    let at = |x: f32, y: f32| rect.min + vec2(x, y) * unit;
    let lines: Vec<Vec<Pos2>> =
        if can_go { vec![vec![at(5.0, 8.5), at(12.0, 16.0), at(19.0, 8.5)]] } else { vec![vec![at(7.0, 7.0), at(17.0, 17.0)], vec![at(17.0, 7.0), at(7.0, 17.0)]] };
    let width = 3.5 * unit;
    for line in lines {
        for pair in line.windows(2) {
            painter.line_segment([pair[0], pair[1]], Stroke::new(width, color));
        }
        for point in line {
            painter.circle_filled(point, width / 2.0, color);
        }
    }
}

/// A number gliding to a new value, the way a CSS transition does.
#[derive(Clone, Copy)]
struct Tween {
    start: f32,
    end: f32,
    began: f32,
    delay: f32,
    duration: f32,
    ease: fn(f32) -> f32,
}

impl Tween {
    fn new(value: f32) -> Self {
        Tween { start: value, end: value, began: 0.0, delay: 0.0, duration: 0.0, ease: theme::ease_out }
    }

    fn at(&self, now: f32) -> f32 {
        let t = if self.duration > 0.0 { (now - self.began - self.delay) / self.duration } else { 1.0 };
        if t >= 1.0 { self.end } else { self.start + (self.end - self.start) * (self.ease)(t.max(0.0)) }
    }

    /// Glides from where it is now to value, unless it's going there already.
    fn to(&mut self, value: f32, now: f32, duration: f32, delay: f32, ease: fn(f32) -> f32) {
        if value == self.end {
            return;
        }
        *self = Tween { start: self.at(now), end: value, began: now, delay, duration, ease };
    }

    fn jump(&mut self, value: f32) {
        *self = Tween::new(value);
    }

    fn is_moving(&self, now: f32) -> bool {
        self.duration > 0.0 && now < self.began + self.delay + self.duration
    }
}

/// Where one disc is drawn: x and y as shares of the board, y from the
/// bottom, and a rise in pixels when the mouse points at it.
#[derive(Clone, Copy)]
struct Sprite {
    x: Tween,
    y: Tween,
    rise: Tween,
    born: f32,
    /// How many discs were below it when it appeared.
    level: usize,
}

/// A disc is known by the game it's in, its size, and which copy of that
/// size it is: two of a size only come from a mistake, but need keys too.
type Key3 = (u32, u32, usize);

#[derive(Clone, Copy)]
struct Placed {
    key: Key3,
    disc: u32,
    peg: usize,
    /// How many discs are below it on its peg.
    level: usize,
    is_lifted: bool,
    is_top: bool,
}

/// Every disc with its place. Discs are known by their size, so that they
/// glide from peg to peg.
fn place_discs(pegs: &[Vec<u32>], tops: [u32; 3], lifted: Option<usize>, round: u32) -> Vec<Placed> {
    let mut placed = Vec::new();
    let mut copies: HashMap<u32, usize> = HashMap::new();
    for (peg_number, peg) in pegs.iter().enumerate() {
        let lifted_at = if lifted == Some(peg_number) { peg.iter().rposition(|disc| *disc == tops[peg_number]) } else { None };
        for (index, &disc) in peg.iter().enumerate() {
            let copy = copies.entry(disc).or_insert(0);
            let key = (round, disc, *copy);
            *copy += 1;
            let is_lifted = lifted_at == Some(index);
            let level = match lifted_at {
                Some(at) if at < index => index - 1,
                _ => index,
            };
            placed.push(Placed { key, disc, peg: peg_number, level, is_lifted, is_top: index + 1 == peg.len() });
        }
    }
    placed
}

/// The mouse button, while it is down on the board.
struct Press {
    peg: usize,
    pos: Pos2,
    can_drag: bool,
    /// Whether the disc was up already when the press began.
    was_lifted: bool,
    is_dragging: bool,
}

#[derive(Clone, Copy)]
struct Drag {
    from: usize,
    offset: Vec2,
    /// The peg under the mouse.
    over: usize,
    was_lifted: bool,
}

pub struct App {
    rules: Rules,
    state: GameState,
    clock: f32,
    over_for: f32,
    /// The peg the mouse is over.
    hovered: Option<usize>,
    press: Option<Press>,
    drag: Option<Drag>,
    sprites: HashMap<Key3, Sprite>,
    board_rect: Rect,
    was_focused: bool,
}

impl App {
    pub fn new(rules: Rules) -> Self {
        let state = state::start_game(&rules, load_size(), load_best(), 0);
        App {
            rules,
            state,
            clock: 0.0,
            over_for: 0.0,
            hovered: None,
            press: None,
            drag: None,
            sprites: HashMap::new(),
            board_rect: Rect::NOTHING,
            was_focused: true,
        }
    }

    pub fn state(&self) -> &GameState {
        &self.state
    }

    /// Where the board was drawn last time.
    pub fn board_rect(&self) -> Rect {
        self.board_rect
    }

    /// A point on a peg, halfway up the board, to click.
    pub fn peg_point(&self, peg: usize) -> Pos2 {
        pos2(self.board_rect.left() + Self::peg_x(peg) * self.board_rect.width(), self.board_rect.center().y)
    }

    // Actions

    fn set_state(&mut self, state: GameState) {
        let changed = state.best != self.state.best;
        self.state = state;
        if changed {
            save_best(&self.state.best);
        }
    }

    pub fn pick(&mut self, peg: usize) {
        self.set_state(state::pick(&self.rules, &self.state, peg));
    }

    fn drop(&mut self, from: usize, to: usize) {
        self.set_state(state::drop(&self.rules, &self.state, from, to));
    }

    fn let_go(&mut self) {
        self.state = state::let_go(&self.state);
    }

    fn restart(&mut self) {
        self.state = state::restart(&self.rules, &self.state);
    }

    fn new_game(&mut self, size: u32) {
        self.state = state::new_game(&self.rules, &self.state, size);
        storage::set(SIZE_KEY, i64::from(size));
    }

    fn start_watch(&mut self) {
        self.state = state::watch(&self.rules, &self.state);
    }

    fn toggle_pause(&mut self) {
        self.state = state::toggle_pause(&self.state, false);
    }

    fn pause(&mut self) {
        self.state = state::toggle_pause(&self.state, true);
    }

    // What the game looks like now

    pub fn is_watching(&self) -> bool {
        self.state.watch.as_ref().is_some_and(|watch| watch.ending.is_none())
    }

    pub fn is_over(&self) -> bool {
        state::is_over(&self.rules, &self.state)
    }

    /// Whether the board takes no moves: the game is over, or Watch has it.
    fn is_locked(&self) -> bool {
        self.is_over() || self.state.watch.is_some()
    }

    pub fn result_shown(&self) -> bool {
        self.is_over() && self.over_for > RESULT_DELAY
    }

    fn tops(&self) -> [u32; 3] {
        [0, 1, 2].map(|peg| state::top_of(&self.rules, &self.state.pegs, peg))
    }

    /// The lifted disc's peg, while you can move it.
    fn active(&self) -> Option<usize> {
        if self.is_locked() { None } else { self.state.lifted }
    }

    /// How long a disc takes to go up, across and down.
    fn timing(&self) -> (f32, f32, f32) {
        if self.state.watch.is_none() {
            return (LIFT, ACROSS, DOWN);
        }
        let period = watch_seconds(self.state.size);
        (period * 0.3, period * 0.25, period * 0.25)
    }

    fn peg_at(&self, x: f32) -> usize {
        let rect = self.board_rect;
        if rect.width() <= 0.0 {
            return 0;
        }
        ((x - rect.left()) / rect.width() * 3.0).floor().clamp(0.0, 2.0) as usize
    }

    // Sizes, as shares of the board

    /// The height of one level of discs.
    fn unit(&self) -> f32 {
        (1.0 - BASE - TOP) / (self.state.size + 2).max(7) as f32
    }

    fn peg_x(peg: usize) -> f32 {
        (peg * 2 + 1) as f32 / 6.0
    }

    fn level_y(&self, level: f32) -> f32 {
        BASE + level * self.unit()
    }

    fn disc_width(&self, disc: u32) -> f32 {
        let size = self.state.size;
        let share = if size > 1 { (disc as f32 - 1.0) / (size as f32 - 1.0) } else { 1.0 };
        (NARROWEST + (WIDEST - NARROWEST) * share.clamp(0.0, 1.0)) / 3.0
    }

    /// A point on the screen from shares of the board, y from the bottom.
    fn at(&self, x: f32, y: f32) -> Pos2 {
        let rect = self.board_rect;
        pos2(rect.left() + x * rect.width(), rect.bottom() - y * rect.height())
    }

    /// A disc's place: x its middle and y its bottom, as shares of the board.
    fn disc_rect(&self, x: f32, y: f32, disc: u32) -> Rect {
        let rect = self.board_rect;
        let size = vec2(self.disc_width(disc) * rect.width(), self.unit() * 0.9 * rect.height());
        let bottom = self.at(x, y);
        Rect::from_min_size(pos2(bottom.x - size.x / 2.0, bottom.y - size.y), size)
    }

    // Input

    fn handle_keys(&mut self, ui: &Ui) {
        let pressed = |key| ui.input_mut(|input| input.consume_key(Modifiers::NONE, key));
        for (key, peg) in [(Key::Num1, 0), (Key::Num2, 1), (Key::Num3, 2)] {
            if pressed(key) {
                self.pick(peg);
            }
        }
        if pressed(Key::Escape) {
            self.let_go();
        }
        if self.is_watching() && (pressed(Key::P) || pressed(Key::Space)) {
            self.toggle_pause();
        }
        // Leaving the window pauses Watch, so it doesn't play on unseen.
        let focused = ui.input(|input| input.focused);
        if self.was_focused && !focused {
            self.pause();
        }
        self.was_focused = focused;
    }

    fn handle_mouse(&mut self, ui: &Ui, board: Rect) {
        let (pressed, released, down, latest, hover) = ui.input(|input| {
            let pointer = &input.pointer;
            (pointer.primary_pressed(), pointer.primary_released(), pointer.primary_down(), pointer.latest_pos(), pointer.hover_pos())
        });
        self.hovered = hover.filter(|pos| board.contains(*pos)).map(|pos| self.peg_at(pos.x));
        if pressed
            && !self.result_shown()
            && let Some(pos) = latest
            && board.contains(pos)
        {
            let peg = self.peg_at(pos.x);
            let lifted = self.state.lifted;
            let can_drag = !self.is_locked() && self.tops()[peg] > 0 && (lifted.is_none() || lifted == Some(peg));
            self.press = Some(Press { peg, pos, can_drag, was_lifted: lifted == Some(peg), is_dragging: false });
        }
        if (down || released)
            && let (Some(press), Some(pos)) = (&mut self.press, latest)
            && press.can_drag
        {
            let offset = pos - press.pos;
            if press.is_dragging || offset.length() >= DRAG_START {
                let starting = !press.is_dragging;
                press.is_dragging = true;
                let (from, was_lifted) = (press.peg, press.was_lifted);
                if starting && !was_lifted {
                    self.pick(from);
                }
                self.drag = Some(Drag { from, offset, over: self.peg_at(pos.x), was_lifted });
            }
        }
        if released && let Some(press) = self.press.take() {
            if press.is_dragging {
                self.settle_dragged();
                self.drag = None;
                let to = latest.map_or(press.peg, |pos| self.peg_at(pos.x));
                self.drop(press.peg, to);
            } else {
                self.pick(press.peg);
            }
        }
    }

    /// Puts the dragged disc where the mouse let go of it, to glide on from there.
    fn settle_dragged(&mut self) {
        let Some(drag) = self.drag else { return };
        let rect = self.board_rect;
        let now = self.clock;
        for placed in self.placed() {
            if placed.peg != drag.from || !placed.is_lifted {
                continue;
            }
            let y = self.dragged_y(&placed, &drag) - drag.offset.y / rect.height().max(1.0);
            if let Some(sprite) = self.sprites.get_mut(&placed.key) {
                sprite.x.jump(sprite.x.at(now) + drag.offset.x / rect.width().max(1.0));
                sprite.y.jump(y);
            }
        }
    }

    /// Where a dragged disc is, before the mouse moves it: lifted if it was
    /// up already, or at its place on the peg.
    fn dragged_y(&self, placed: &Placed, drag: &Drag) -> f32 {
        if drag.was_lifted { self.level_y(self.state.size as f32 + 1.0) } else { self.level_y(placed.level as f32) }
    }

    // Animation

    fn placed(&self) -> Vec<Placed> {
        place_discs(&self.state.pegs, self.tops(), self.state.lifted, self.state.round)
    }

    /// The peg whose top disc the mouse points at, ready to be lifted.
    fn pointed(&self) -> Option<usize> {
        let hovered = self.hovered?;
        (!self.is_locked() && self.state.lifted.is_none() && self.tops()[hovered] > 0).then_some(hovered)
    }

    /// Moves Watch and the animations on. Returns whether anything is still moving.
    fn animate(&mut self, seconds: f32) -> bool {
        self.clock += seconds;
        if self.is_watching() {
            let next = state::advance_watch(&self.rules, &self.state, seconds);
            self.set_state(next);
        }
        let now = self.clock;
        let (lift, across, down) = self.timing();
        let last = self.state.last;
        let pointed = self.pointed();
        let height = self.unit() * 0.9 * self.board_rect.height();
        let mut moving = false;
        let mut alive = HashMap::new();
        for placed in self.placed() {
            let x = Self::peg_x(placed.peg);
            let y = self.level_y(if placed.is_lifted { self.state.size as f32 + 1.0 } else { placed.level as f32 });
            let mut sprite = self.sprites.get(&placed.key).copied().unwrap_or(Sprite {
                x: Tween::new(x),
                y: Tween::new(y),
                rise: Tween::new(0.0),
                born: now,
                level: placed.level,
            });
            match self.drag {
                Some(drag) if drag.from == placed.peg && placed.is_lifted => {
                    sprite.x.jump(x);
                    sprite.y.jump(self.dragged_y(&placed, &drag));
                }
                _ => {
                    let is_landing = matches!(last, Some(Event::Moved { to, disc, is_dragged: false, .. })
                        if disc == placed.disc && to == placed.peg && placed.is_top);
                    sprite.x.to(x, now, across, 0.0, theme::ease_in_out);
                    if is_landing {
                        sprite.y.to(y, now, down, across, theme::ease_in);
                    } else {
                        sprite.y.to(y, now, lift, 0.0, theme::ease_out);
                    }
                    let rise = if placed.is_top && Some(placed.peg) == pointed { 0.12 * height } else { 0.0 };
                    sprite.rise.to(rise, now, SETTLE, 0.0, theme::ease_out);
                }
            }
            moving |= sprite.x.is_moving(now) || sprite.y.is_moving(now) || sprite.rise.is_moving(now);
            moving |= now < sprite.born + sprite.level as f32 * DROP_IN_STEP + DROP_IN;
            alive.insert(placed.key, sprite);
        }
        self.sprites = alive;
        self.over_for = if self.is_over() { self.over_for + seconds } else { 0.0 };
        moving || self.is_watching() || (self.is_over() && self.over_for <= RESULT_DELAY + 0.1)
    }

    // Drawing

    fn draw_board(&self, painter: &Painter) {
        let rect = self.board_rect;
        let (width, height) = (rect.width(), rect.height());
        let size = self.state.size;
        let unit = self.unit();
        let pegs = &self.state.pegs;

        // The base, with each peg's key on it.
        let base = Rect::from_min_max(
            pos2(rect.left() + width * 0.015, rect.bottom() - height * 0.09),
            pos2(rect.right() - width * 0.015, rect.bottom() - height * 0.01),
        );
        draw_base(painter, base);
        let key_size = (height * 0.055).clamp(10.0, 15.0);
        for peg in 0..3 {
            let x = self.at(Self::peg_x(peg), 0.0).x;
            painter.text(pos2(x, base.center().y), Align2::CENTER_CENTER, (peg + 1).to_string(), ui::bold(key_size), KEY_INK);
        }

        // Where the tower has to go: outlines on the right peg, just inside
        // each disc's place, so a disc there hides it whole.
        let goal = theme::mix(theme::BOARD, theme::WHITE, 0.13);
        for level in 0..size {
            let place = self.disc_rect(Self::peg_x(2), self.level_y(level as f32), size - level);
            ui::dashed_stadium(painter, place.shrink(1.0), Stroke::new(2.0, goal), 6.0, 4.0);
        }

        // The poles.
        let pole_width = (width * 0.015).clamp(6.0, 12.0);
        let pole_height = (size as f32 + 0.6) * unit * height;
        for peg in 0..3 {
            let foot = self.at(Self::peg_x(peg), BASE);
            draw_pole(painter, Rect::from_min_max(pos2(foot.x - pole_width / 2.0, foot.y - pole_height), pos2(foot.x + pole_width / 2.0, foot.y)));
        }

        // Over the other pegs while a disc is up: an arrow where it may land,
        // a cross where it may not.
        if let Some(active) = self.active() {
            let aim = self.drag.map(|drag| drag.over).or(self.hovered);
            let mark = (unit * 0.8 * height).max(8.0);
            let bob = (self.clock / BOB) % 2.0;
            let bob = theme::ease_in_out(if bob <= 1.0 { bob } else { 2.0 - bob });
            for peg in (0..3).filter(|peg| *peg != active) {
                let can_go = state::can_move(&self.rules, pegs, active, peg);
                let color = match (can_go, Some(peg) == aim) {
                    (true, true) => theme::WHITE,
                    (true, false) => theme::GREEN,
                    (false, true) => BLOCKED_AIM,
                    (false, false) => theme::RED,
                };
                let bottom = self.at(Self::peg_x(peg), self.level_y(pegs[peg].len() as f32 + 0.2));
                let drop = if can_go { bob * 0.18 * mark } else { 0.0 };
                draw_mark(painter, Rect::from_min_size(pos2(bottom.x - mark / 2.0, bottom.y - mark + drop), Vec2::splat(mark)), can_go, color);
            }
        }

        // The discs: the ones that stay put first, then the lifted and dragged ones.
        let placed = self.placed();
        let pointed = self.pointed();
        for each in placed.iter().filter(|each| !each.is_lifted).chain(placed.iter().filter(|each| each.is_lifted)) {
            self.draw_disc(painter, each, pointed);
        }
    }

    fn draw_disc(&self, painter: &Painter, placed: &Placed, pointed: Option<usize>) {
        let Some(sprite) = self.sprites.get(&placed.key) else { return };
        let now = self.clock;
        let drag = self.drag.filter(|drag| drag.from == placed.peg && placed.is_lifted);
        let mut place = self.disc_rect(sprite.x.at(now), sprite.y.at(now), placed.disc).translate(vec2(0.0, -sprite.rise.at(now)));
        if let Some(drag) = drag {
            place = place.translate(drag.offset);
        }
        // Discs land on the left peg one after another when a game starts.
        let t = (now - sprite.born - sprite.level as f32 * DROP_IN_STEP) / DROP_IN;
        if t <= 0.0 {
            return;
        }
        let shown = theme::ease_out(t);
        place = place.translate(vec2(0.0, -(1.0 - shown) * 0.6 * place.height()));

        let is_dragged = drag.is_some();
        let is_lifted = placed.is_lifted && drag.is_none_or(|drag| drag.was_lifted);
        if is_dragged || is_lifted {
            let (offset, blur, alpha) = if is_dragged { (8, 16, 128.0) } else { (6, 12, 115.0) };
            let shadow = Shadow { offset: [0, offset], blur, spread: 0, color: Color32::from_black_alpha((alpha * shown) as u8) };
            painter.add(shadow.as_shape(place, (place.height() / 2.0).min(255.0) as u8));
        }
        let board_height = self.board_rect.height();
        let bright = placed.is_top && Some(placed.peg) == pointed;
        let band = self.unit() * 0.12 * board_height;
        let font_size = (self.unit() * 0.52 * board_height).max(8.0);
        draw_disc_shape(painter, place, placed.disc, band, shown, bright, font_size);
    }
}

impl kit::Game for App {
    fn ui(&mut self, ui: &mut Ui) {
        let seconds = ui.input(|input| input.stable_dt).min(0.1);

        // Sizes: the board is twice as wide as it is tall, and gets the room
        // the header and the controls leave.
        let area = ui.max_rect().shrink2(vec2(24.0, 12.0));
        let width = (area.width() - 20.0).min(748.0).min((area.height() - 214.0) * 2.0).max(320.0);
        let width = (width / 2.0).floor() * 2.0;
        let column = Rect::from_min_size(pos2(area.center().x - width / 2.0 - 10.0, area.top()), vec2(width + 20.0, area.height()));
        let top = column.top() + 66.0;
        let board = Rect::from_min_size(pos2(column.left() + 10.0, top + 24.0), vec2(width, width / 2.0));
        self.board_rect = board;
        let frame = board.expand(10.0);

        self.handle_keys(ui);
        ui.interact(board, ui.id().with("board"), Sense::click_and_drag());
        self.handle_mouse(ui, board);
        let moving = self.animate(seconds);

        let size = self.state.size;
        let fewest = (self.rules.fewest_moves)(size);
        let moves = self.state.moves;
        let best = self.state.best.get(&size).map_or("–".to_owned(), u32::to_string);
        let stats = [("Moves", moves.to_string()), ("Fewest", fewest.to_string()), ("Best", best)];
        ui::header(ui, column, "Towers", &stats);
        ui::board_frame(ui.painter(), board);
        self.draw_board(ui.painter());

        // The line under the board, and the controls.
        let readout = describe_state(&self.rules, &self.state);
        ui::wrapped(ui.painter(), pos2(frame.left(), frame.bottom() + 12.0), &readout, ui::regular(16.0), theme::MUTED, frame.width());
        let row = Rect::from_min_size(pos2(frame.left(), frame.bottom() + 72.0), vec2(frame.width(), 40.0));
        let mut action: Option<Action> = None;
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::left_to_right(Align::Center)), |ui| {
            let selected = SIZES.iter().position(|each| *each == size);
            if let Some(index) = ui::choice_row(ui, "Discs", &SIZE_NAMES, selected, true) {
                let size = SIZES[index];
                action = Some(Box::new(move |app: &mut App| app.new_game(size)));
            }
        });
        let watching = self.is_watching();
        let is_paused = self.state.watch.as_ref().is_some_and(|watch| watch.is_paused);
        let can_restart = moves > 0 || self.state.watch.is_some();
        ui.scope_builder(UiBuilder::new().max_rect(row).layout(Layout::right_to_left(Align::Center)), |ui| {
            ui.spacing_mut().item_spacing.x = 8.0;
            if watching {
                if ui::button(ui, "Stop", Look::Plain, true).clicked() {
                    action = Some(Box::new(App::restart));
                }
                let label = if is_paused { "Resume" } else { "Pause" };
                let min_width = ui::text_width(ui, "Resume", ui::bold(16.0)) + 32.0;
                if ui::button_min_width(ui, label, Look::Primary, true, min_width).clicked() {
                    action = Some(Box::new(App::toggle_pause));
                }
            } else {
                if ui::button(ui, "Restart", Look::Plain, can_restart).clicked() {
                    action = Some(Box::new(App::restart));
                }
                if ui::button(ui, "Watch", Look::Plain, true).clicked() {
                    action = Some(Box::new(App::start_watch));
                }
            }
        });

        // The end of the game.
        if self.result_shown() {
            let by_solver = self.state.watch.is_some();
            let line = if by_solver {
                "That was the solver. Now you try!".to_owned()
            } else if moves <= fewest {
                "The fewest moves there can be.".to_owned()
            } else {
                format!("It can be done in {fewest}.")
            };
            let lines = [line];
            let panel = ui::Panel {
                title: (self.rules.rating)(moves, size),
                lines: &lines,
                score: Some(moves.to_string()),
                unit: Some(if moves == 1 { "move" } else { "moves" }),
                badge: self.state.is_record.then_some("New best"),
                buttons: &[if by_solver { "Your turn" } else { "Play again" }],
                ..ui::Panel::default()
            };
            if ui::result_panel_with(ui, board, &panel).clicked.is_some() {
                action = Some(Box::new(App::restart));
            }
        }

        if let Some(action) = action {
            action(self);
        }
        if moving || self.active().is_some() || self.drag.is_some() || self.press.is_some() {
            ui.ctx().request_repaint();
        }
    }
}
