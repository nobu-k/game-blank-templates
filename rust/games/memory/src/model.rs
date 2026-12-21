//! The shapes of Memory's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// Cards in a row and in a column. 4 × 4 makes 8 pairs, and 6 × 6 makes 18.
pub const SIZES: [usize; 2] = [4, 6];

/// How long two cards stay face up before the turn ends, in seconds.
pub const PAIR_PAUSE: f32 = 0.8;
pub const MISS_PAUSE: f32 = 1.1;

/// Down: face down. Up: face up during a turn. Found: part of a pair that
/// was found, so face up for the rest of the game.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Down,
    Up,
    Found,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Card {
    /// Two cards with the same picture make a pair. pictures.rs draws them.
    pub picture: usize,
    pub status: Status,
}

/// One step of the keyboard cursor: `Move { col: 1, row: 0 }` is one card to the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub col: i32,
    pub row: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub size: usize,
    /// The cards row by row, top left first, so a card is at cards[row * size + col].
    pub cards: Vec<Card>,
    /// How many cards have been turned over in this game.
    pub flips: u32,
    /// For each size, the fewest turns a game was won in. No entry before the first win.
    pub best: BTreeMap<usize, u32>,
    /// Whether this game was won with a new best score.
    pub is_record: bool,
}
