//! The shapes of Falling Blocks' data, and the numbers that define the game.

/// The well is 10 columns wide and 20 rows deep.
pub const COLS: i32 = 10;
pub const ROWS: i32 = 20;

/// A position in the well, or in a piece's box. Column 0 is on the left, and
/// row 0 at the top, so rows count down the screen. They can be negative or
/// too big: then the cell is outside the well.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// The seven shapes of four blocks, named after the letters they look like.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Shape {
    I,
    O,
    T,
    S,
    Z,
    J,
    L,
}

pub const SHAPES: [Shape; 7] = [
    Shape::I,
    Shape::O,
    Shape::T,
    Shape::S,
    Shape::Z,
    Shape::J,
    Shape::L,
];

const fn cell(col: i32, row: i32) -> Cell {
    Cell { col, row }
}

impl Shape {
    /// The shape's four blocks as it first appears, in a square box with its
    /// top left corner at Cell { col: 0, row: 0 }:
    ///
    /// ```text
    /// I . . . .   O # #   T . # .   S . # #   Z # # .   J # . .   L . . #
    ///   # # # #     # #     # # #     # # .     . # #     # # #     # # #
    ///   . . . .             . . .     . . .     . . .     . . .     . . .
    ///   . . . .
    /// ```
    pub const fn blocks(self) -> [Cell; 4] {
        match self {
            Shape::I => [cell(0, 1), cell(1, 1), cell(2, 1), cell(3, 1)],
            Shape::O => [cell(0, 0), cell(1, 0), cell(0, 1), cell(1, 1)],
            Shape::T => [cell(1, 0), cell(0, 1), cell(1, 1), cell(2, 1)],
            Shape::S => [cell(1, 0), cell(2, 0), cell(0, 1), cell(1, 1)],
            Shape::Z => [cell(0, 0), cell(1, 0), cell(1, 1), cell(2, 1)],
            Shape::J => [cell(0, 0), cell(0, 1), cell(1, 1), cell(2, 1)],
            Shape::L => [cell(2, 0), cell(0, 1), cell(1, 1), cell(2, 1)],
        }
    }

    /// How many cells wide and high the shape's box is. A piece turns in it.
    pub const fn box_size(self) -> i32 {
        match self {
            Shape::I => 4,
            Shape::O => 2,
            _ => 3,
        }
    }
}

/// A piece: its blocks in its box, and where in the well the box is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Piece {
    pub shape: Shape,
    /// Where the four blocks are in the box, which changes as the piece turns.
    pub blocks: [Cell; 4],
    /// The column of the box's left edge in the well.
    pub col: i32,
    /// The row of the box's top edge in the well.
    pub row: i32,
}

/// One square of the well: the shape of the block that landed there, or None.
pub type Square = Option<Shape>;

/// The well, row by row from the top, so `well[row][col]` is one square.
pub type Well = Vec<Vec<Square>>;

/// What `next_from_bag` returns: the shape to play, and what's left in the bag.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Draw {
    pub shape: Shape,
    pub bag: Vec<Shape>,
}

/// How long a piece can lie on something before it locks, in seconds.
pub const LOCK_SECONDS: f64 = 0.5;

/// How long full rows flash before they disappear, in seconds.
pub const CLEAR_SECONDS: f64 = 0.3;

/// Every this many rows cleared, the level goes up.
pub const ROWS_PER_LEVEL: u32 = 10;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Waiting for the first key press.
    Ready,
    /// Pieces fall.
    Playing,
    /// Stopped, and can go on.
    Paused,
    /// A new piece didn't fit in the well.
    Over,
}

/// What the last piece that landed did, for the line under the well.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Clear {
    pub lines: u32,
    pub points: u32,
    /// The level it reached, if it went up.
    pub level: Option<u32>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub well: Well,
    /// The piece that falls. None while full rows flash.
    pub piece: Option<Piece>,
    /// The shape that comes after this piece.
    pub next: Shape,
    /// The shapes not yet played in this round of seven.
    pub bag: Vec<Shape>,
    /// The rows that flash before they go. Empty most of the time.
    pub clearing: Vec<usize>,
    pub score: u32,
    /// How many rows have been cleared. The level goes up every ten.
    pub lines: u32,
    pub best: u32,
    pub status: Status,
    /// Seconds since the piece last fell a row, or since full rows started to flash.
    pub wait: f64,
    pub last_clear: Option<Clear>,
    /// Whether this game ended with a new best score.
    pub is_record: bool,
}
