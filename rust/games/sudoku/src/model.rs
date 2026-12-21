//! The shapes of Sudoku's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// The 81 cells row by row, from the top left corner: cell 0 is the top left
/// one, cell 8 the top right one and cell 80 the bottom right one. Each holds a
/// digit from 1 to 9, or 0 if it's empty.
pub type Grid = [u8; 81];

/// The pencil marks in one cell: the digits the player thinks might go there.
pub type Marks = Vec<u8>;

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

pub const LEVELS: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

impl Level {
    /// The name in saved best times.
    pub fn id(self) -> &'static str {
        match self {
            Level::Easy => "easy",
            Level::Medium => "medium",
            Level::Hard => "hard",
        }
    }

    /// The name on the screen.
    pub fn name(self) -> &'static str {
        match self {
            Level::Easy => "Easy",
            Level::Medium => "Medium",
            Level::Hard => "Hard",
        }
    }
}

/// Where the player is on the grid. Row 0 is at the top, column 0 on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Position {
    pub row: usize,
    pub col: usize,
}

/// A digit that has to go in a cell, because it's the only one that fits there.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Single {
    pub cell: usize,
    pub digit: u8,
}

/// What the last action did, when the line under the grid should say so.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Notice {
    Hint { cell: usize, digit: u8 },
    Wrong { cell: usize },
    Stuck,
    Given,
    Filled,
    NoSolution,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub level: Level,
    /// Which puzzle of the level this is: its index in puzzles(level).
    pub number: usize,
    /// The digits the puzzle came with, which can't change.
    pub givens: Grid,
    pub solution: Grid,
    /// The givens and the player's digits.
    pub grid: Grid,
    /// The pencil marks of every cell. They show only while the cell is empty.
    pub marks: Vec<Marks>,
    pub selected: Option<Position>,
    /// Whether typing a digit pencils it in rather than writing it.
    pub pencil: bool,
    pub hints: u32,
    /// When the game began and ended, in seconds.
    pub started_at: f64,
    pub ended_at: Option<f64>,
    /// The solver's grid once the player gives up.
    pub shown: Option<Grid>,
    /// The fastest solve for each level, in whole seconds.
    pub best: BTreeMap<Level, u32>,
    /// Whether solving this game set a new best.
    pub is_record: bool,
    pub notice: Option<Notice>,
}
