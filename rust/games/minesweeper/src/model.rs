//! The shapes of Minesweeper's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// The timer stops here.
pub const MAX_SECONDS: u32 = 999;

/// One square of the board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct Square {
    pub is_mine: bool,
    pub is_revealed: bool,
    pub is_flagged: bool,
}

/// A position on the board. Column 0 is on the left, row 0 at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: usize,
    pub row: usize,
}

/// Rows from top to bottom, each a Vec of squares from left to right, so the
/// square at a cell is board[cell.row][cell.col]. Boards are square: as many
/// rows as columns.
pub type Board = Vec<Vec<Square>>;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Level {
    pub id: &'static str,
    pub name: &'static str,
    pub size: usize,
    pub mines: usize,
}

pub const LEVELS: [Level; 2] = [
    Level { id: "beginner", name: "Beginner", size: 9, mines: 10 },
    Level { id: "intermediate", name: "Intermediate", size: 16, mines: 40 },
];

/// Before the first click, during the game, and after it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Ready,
    Playing,
    Won,
    Lost,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub level: Level,
    pub board: Board,
    pub phase: Phase,
    /// Picks the random numbers that place the mines on the first click.
    pub seed: u64,
    /// When the first square was revealed and when the game ended, in seconds.
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
    /// The mines that were set off, if the game was lost.
    pub exploded: Vec<Cell>,
    /// The best time in seconds for each level that has been won, by level id.
    pub best: BTreeMap<&'static str, u32>,
    /// Whether this game was won with a new best time.
    pub is_record: bool,
}
