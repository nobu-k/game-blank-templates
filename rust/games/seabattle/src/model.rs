//! The shapes of Sea Battle's data, and the numbers that define the game.

/// The grid has SIZE columns and SIZE rows.
pub const SIZE: i32 = 10;

/// How long each ship of a fleet is, in the order they're placed.
pub const FLEET: [i32; 5] = [5, 4, 3, 3, 2];

/// What the ships are called, in the same order as FLEET.
pub const SHIP_NAMES: [&str; 5] = ["carrier", "cruiser", "frigate", "submarine", "patrol boat"];

/// A square of a grid. Column 0 is on the left, row 0 at the top. A
/// learner's code can make squares off the grid, so these can be negative.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// An Across ship goes right from its start, a Down ship downwards.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Across,
    Down,
}

pub const DIRECTIONS: [Direction; 2] = [Direction::Across, Direction::Down];

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Ship {
    /// The square at its left end, or at its top end if it goes down.
    pub start: Cell,
    /// How many squares long it is: an i32, so it adds to a column or a row.
    pub length: i32,
    pub direction: Direction,
}

/// What a shot found: nothing, a ship, or the last square of a ship.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ShotResult {
    Miss,
    Hit,
    Sunk,
}

/// Easy fires at random. Hard hunts around its hits.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Hard,
}

pub const LEVELS: [Level; 2] = [Level::Easy, Level::Hard];

/// How many games you won and lost.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub wins: u32,
    pub losses: u32,
}

/// A score for each level, in the order of LEVELS: tally[level as usize].
pub type Tally = [Score; 2];

/// First you place your fleet, then the battle begins.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    Placing,
    Battle,
}

/// Who fires next, or who won.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Player,
    Computer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub level: Level,
    pub tally: Tally,
    pub phase: Phase,
    /// Which way the next ship you place points.
    pub direction: Direction,
    /// Your ships: the ones placed so far, while placing.
    pub player_fleet: Vec<Ship>,
    pub computer_fleet: Vec<Ship>,
    /// The squares you fired at on the computer's grid, oldest first.
    pub player_shots: Vec<Cell>,
    /// The squares the computer fired at on your grid, oldest first.
    pub computer_shots: Vec<Cell>,
}
