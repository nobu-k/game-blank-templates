//! The shapes of the 15 Puzzle's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// How many tiles wide the puzzle is: 3 makes the 8 Puzzle, 4 the 15 Puzzle.
pub const SIZES: [usize; 2] = [3, 4];

/// How many random slides mix up a new puzzle, for each size.
pub const SHUFFLE_MOVES: [(usize, usize); 2] = [(3, 200), (4, 600)];

/// The tiles from left to right, row by row from the top. The gap is a 0, so
/// the solved 8 Puzzle is `vec![1, 2, 3, 4, 5, 6, 7, 8, 0]`.
pub type Tiles = Vec<u8>;

/// A place in the frame. Row 0 is at the top, column 0 on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub row: i32,
    pub col: i32,
}

/// Which way an arrow key points, as a step in rows and columns: left is
/// `Direction { row: 0, col: -1 }`, down is `Direction { row: 1, col: 0 }`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Direction {
    pub row: i32,
    pub col: i32,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub size: usize,
    /// The tiles as this game began, for Restart.
    pub start: Tiles,
    pub tiles: Tiles,
    /// The tiles before the last move, to say what it did.
    pub previous: Option<Tiles>,
    /// Every tile that slid counts as one move.
    pub moves: u32,
    /// When the first move was made, in seconds on the game's clock.
    pub started_at: Option<f64>,
    pub solved_at: Option<f64>,
    /// A puzzle that began solved can't set a best.
    pub started_solved: bool,
    /// The fewest moves for each size. A size without one has no entry.
    pub best: BTreeMap<usize, u32>,
    /// Whether solving this game set a new best.
    pub is_record: bool,
}
