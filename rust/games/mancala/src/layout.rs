//! Where the pits, stores and stones are drawn, in board units: the board is
//! WIDTH by HEIGHT, and the window scales it to fit.

use kit::egui::{Pos2, Vec2, pos2, vec2};

pub const WIDTH: f32 = 800.0;
pub const HEIGHT: f32 = 284.0;

/// Each pit and store has a column 100 wide: purple's store, six pits, green's store.
pub const COLUMN: f32 = 100.0;
pub const PIT_RADIUS: f32 = 40.0;
pub const TOP_ROW: f32 = 82.0;
pub const BOTTOM_ROW: f32 = 202.0;

/// The two rows of pits each lie in a tray, and the stores are as tall as both.
pub const TRAY_TOP: f32 = 34.0;
pub const TRAY_BOTTOM: f32 = 250.0;
pub const MIDDLE: f32 = (TRAY_TOP + TRAY_BOTTOM) / 2.0;
pub const TRAY_HEIGHT: f32 = 96.0;
pub const TRAY_LEFT: f32 = 104.0;
pub const TRAY_WIDTH: f32 = 592.0;
pub const STORE_WIDTH: f32 = 84.0;

/// Where the numbers go: above the top row and below the bottom one.
pub const TOP_LABELS: f32 = 17.0;
pub const BOTTOM_LABELS: f32 = 268.0;

pub fn is_store(index: usize) -> bool {
    index == 6 || index == 13
}

/// Whether index is on the top row, or is purple's store on the left.
pub fn is_top(index: usize) -> bool {
    index > 6
}

/// The column of a pit or store from the left: 0 is purple's store, 7 green's.
pub fn column_of(index: usize) -> usize {
    match index {
        13 => 0,
        6 => 7,
        index if index < 6 => index + 1,
        index => 13 - index.min(13),
    }
}

/// The middle of a pit or store.
pub fn center_of(index: usize) -> Pos2 {
    let x = column_of(index) as f32 * COLUMN + COLUMN / 2.0;
    if is_store(index) {
        pos2(x, MIDDLE)
    } else {
        pos2(x, if is_top(index) { TOP_ROW } else { BOTTOM_ROW })
    }
}

/// The pit under a point, or None if there is none.
pub fn pit_at(point: Pos2) -> Option<usize> {
    let column = (point.x / COLUMN).floor();
    if !(1.0..=6.0).contains(&column) || point.y < TRAY_TOP - 20.0 || point.y > TRAY_BOTTOM + 20.0 {
        return None;
    }
    let column = column as usize;
    Some(if point.y < MIDDLE { 13 - column } else { column - 1 })
}

/// Where the number of stones in a pit or store is written.
pub fn label_of(index: usize) -> Pos2 {
    pos2(center_of(index).x, if is_top(index) { TOP_LABELS } else { BOTTOM_LABELS })
}

/// Where the hand hovers over a pit or store: at its edge, toward the middle.
pub fn hand_of(index: usize) -> Pos2 {
    let center = center_of(index);
    if is_store(index) {
        center
    } else if is_top(index) {
        center + vec2(0.0, PIT_RADIUS)
    } else {
        center - vec2(0.0, PIT_RADIUS)
    }
}

/// Where a stone lies, from the middle of its pit or store, and how big it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stone {
    pub offset: Vec2,
    pub r: f32,
    /// Which of the four shades it has.
    pub shade: usize,
}

/// Stones in a pit, spiraling out from the middle. Up to 10 have their full
/// size, and more get smaller so that they still fit.
fn pit_stones(count: usize, index: usize) -> Vec<Stone> {
    let golden_angle = std::f32::consts::PI * (3.0 - 5f32.sqrt());
    let scale = (10.0 / count.max(10) as f32).sqrt();
    let spread = 9.6 * scale;
    let turn = index as f32 * 1.7;
    (0..count)
        .map(|stone| {
            let angle = stone as f32 * golden_angle + turn;
            let distance = spread * (stone as f32 + 0.5).sqrt();
            Stone { offset: vec2(angle.cos(), angle.sin()) * distance, r: (9.0 * scale).max(3.5), shade: (index * 5 + stone * 3) % 4 }
        })
        .collect()
}

/// Places in a store, closest to its middle first, in rows that interlock.
fn store_places() -> Vec<Vec2> {
    let mut places = Vec::new();
    for row in -6i32..=6 {
        let xs: &[f32] = if row % 2 == 0 { &[-25.5, -8.5, 8.5, 25.5] } else { &[-17.0, 0.0, 17.0] };
        places.extend(xs.iter().map(|&x| vec2(x, row as f32 * 15.0)));
    }
    let distance = |place: &Vec2| (place.x / 0.8).powi(2) + (place.y / 2.4).powi(2);
    places.sort_by(|a, b| distance(a).total_cmp(&distance(b)));
    places
}

/// Stones in a store, heaped from the middle out.
fn store_stones(count: usize, index: usize) -> Vec<Stone> {
    let places = store_places();
    let scale = (places.len() as f32 / count.max(places.len()) as f32).sqrt();
    (0..count)
        .map(|stone| {
            let place = places[stone % places.len()];
            let wobble = ((stone * 7 + index) % 5) as f32 - 2.0;
            Stone { offset: vec2(place.x * scale + wobble * 0.6, place.y * scale - wobble * 0.5), r: 8.2 * scale, shade: (index + stone * 3) % 4 }
        })
        .collect()
}

/// Where to draw the stones of a pit or store, around its middle.
pub fn stones_of(count: usize, index: usize) -> Vec<Stone> {
    if is_store(index) { store_stones(count, index) } else { pit_stones(count, index) }
}
