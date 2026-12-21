//! The shapes of Nonogram's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// What a square holds: nothing yet, a filled square, or a cross: "this one
/// stays empty".
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    Empty,
    Filled,
    Crossed,
}

/// The squares of one row from left to right, or of one column from the top.
pub type Line = Vec<Mark>;

/// Rows from top to bottom, each a Vec of marks from left to right, so the
/// mark at a cell is grid[row][col]. Grids are square.
pub type Grid = Vec<Line>;

/// A square on the grid. Column 0 is on the left, row 0 at the top.
/// They can be negative or too big: then the cell is off the grid.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// The lengths of the runs of filled squares in a line, in order, as the
/// numbers beside a row or above a column show them. A line with no filled
/// squares has none, and shows a 0.
pub type Clue = Vec<usize>;

#[derive(Clone, Debug, PartialEq, Default)]
pub struct Clues {
    /// One clue for each row, from the top.
    pub rows: Vec<Clue>,
    /// One clue for each column, from the left.
    pub columns: Vec<Clue>,
}

pub const SIZES: [usize; 2] = [5, 10];
pub const DEFAULT_SIZE: usize = 5;

/// How likely each square of a Random puzzle is to be filled.
pub const FILL_CHANCE: f64 = 0.6;

/// A hand-made picture, or one made of random squares.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Picture,
    Random,
}

pub const KINDS: [Kind; 2] = [Kind::Picture, Kind::Random];

/// The color a solved picture shows in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum PictureColor {
    Red,
    Yellow,
    Blue,
    Green,
    Purple,
}

pub const PICTURE_COLORS: [PictureColor; 5] =
    [PictureColor::Red, PictureColor::Yellow, PictureColor::Blue, PictureColor::Green, PictureColor::Purple];

#[derive(Clone, Debug, PartialEq)]
pub struct Picture {
    /// What it shows, as in "It’s a heart".
    pub name: &'static str,
    pub color: PictureColor,
    /// Filled and empty squares only.
    pub grid: Grid,
}

/// What a click does: fill squares, or cross them out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tool {
    Fill,
    Cross,
}

/// A click or drag that is still going on.
#[derive(Clone, Debug, PartialEq)]
pub struct Stroke {
    /// Where it began, and the square it has reached.
    pub from: Cell,
    pub to: Cell,
    /// The mark the first square had, and the one it got. The stroke gives the
    /// new mark to the squares on its line that had the same one as the first.
    pub was: Mark,
    pub mark: Mark,
    /// The grid before the stroke began.
    pub before: Grid,
}

/// How many random pictures to try for one that needs no guessing.
pub const RANDOM_TRIES: usize = 40;

/// The clock stops at 99:59.
pub const MAX_SECONDS: u32 = 99 * 60 + 59;

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub size: usize,
    pub kind: Kind,
    /// Which picture of the size this is, or None for a random one.
    pub number: Option<usize>,
    /// What the picture shows, or None for a random one.
    pub name: Option<&'static str>,
    pub color: PictureColor,
    pub clues: Clues,
    /// The player's marks.
    pub grid: Grid,
    /// The grid before each earlier stroke, oldest first, for Undo.
    pub past: Vec<Grid>,
    pub stroke: Option<Stroke>,
    /// When the first mark was made and when the puzzle was solved, in seconds.
    pub started_at: Option<f64>,
    pub ended_at: Option<f64>,
    /// The fastest solve for each size, in whole seconds. A size without one isn't in it.
    pub best: BTreeMap<usize, u32>,
    /// Whether solving this puzzle set a new best time.
    pub is_record: bool,
}
