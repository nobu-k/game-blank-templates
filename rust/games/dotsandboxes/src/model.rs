//! The shapes of Dots and Boxes' data, and the numbers that define the game.

/// Boxes in a row and in a column: 3 × 3, 4 × 4 or 5 × 5.
pub const SIZES: [i32; 3] = [3, 4, 5];

/// Blue begins. With 1 player, you are blue and the computer is red.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    Blue,
    Red,
}

/// A place on the board, measured in boxes. The top left dot is at
/// Point { x: 0.0, y: 0.0 }, the dot to its right at Point { x: 1.0, y: 0.0 },
/// and the middle of the top left box at Point { x: 0.5, y: 0.5 }.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Point {
    pub x: f64,
    pub y: f64,
}

/// Which way a line goes from its first dot: across to the right, or down.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Dir {
    Across,
    Down,
}

/// A line between two neighboring dots. It starts at the dot in column `col`
/// and row `row` (both counted from 0 at the top left) and goes across to
/// the dot on its right, or down to the dot below.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Line {
    pub dir: Dir,
    pub col: i32,
    pub row: i32,
}

/// A box, by the column and row of its top left dot.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Box {
    pub col: i32,
    pub row: i32,
}

/// Who owns each box, row by row from the top: owners[row][col]. None while
/// nobody does.
pub type Owners = Vec<Vec<Option<Player>>>;

/// How many boxes each player owns.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Scores {
    pub blue: usize,
    pub red: usize,
}

/// One game in play.
#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    /// Boxes in a row and in a column.
    pub size: i32,
    /// Every line drawn so far, oldest first.
    pub lines: Vec<Line>,
    pub owners: Owners,
    /// Whose turn it is.
    pub turn: Player,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
}

pub const LEVELS: [Level; 2] = [Level::Easy, Level::Medium];

/// A line that was drawn, who drew it, and how many boxes it took.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub line: Line,
    pub player: Player,
    pub taken: usize,
}

/// What the game keeps track of: the options, the game, and how it got there.
#[derive(Clone, Debug, PartialEq)]
pub struct Match {
    /// 1: you play blue against the computer. 2: two people take turns.
    pub players: u8,
    pub level: Level,
    pub size: i32,
    pub game: GameState,
    /// Every line of this game, oldest first.
    pub moves: Vec<Move>,
}
