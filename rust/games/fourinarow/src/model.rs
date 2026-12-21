//! The shapes of Four in a Row's data, and the numbers that define the game.

/// Red always begins. Red discs are round, yellow ones square.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Disc {
    Red,
    Yellow,
}

pub const COLS: usize = 7;
pub const ROWS: usize = 6;

/// The grid row by row, starting at the top: board[row][col]. Row 0 is the
/// top row and row 5 the bottom one, column 0 is on the left. Each space
/// holds Some(disc), or None while it's empty.
pub type Board = [[Option<Disc>; COLS]; ROWS];

pub const EMPTY_BOARD: Board = [[None; COLS]; ROWS];

/// A position on the board. Column 0 is on the left, row 0 at the top.
/// They can be negative or too big: then the cell is off the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// How far one step goes, such as Cell { col: 1, row: 0 } for one to the right.
pub type Direction = Cell;

/// The four ways a line can run. The other four (left, up, ...) are the same
/// lines walked from the other end.
pub const DIRECTIONS: [Direction; 4] =
    [Cell { col: 1, row: 0 }, Cell { col: 0, row: 1 }, Cell { col: 1, row: 1 }, Cell { col: 1, row: -1 }];

/// Who got four in a row, and where.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Win {
    pub disc: Disc,
    pub cells: Vec<Cell>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

pub const LEVELS: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

/// Who red plays against: the computer at one of its levels, or a friend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opponent {
    Easy,
    Medium,
    Hard,
    Friend,
}

pub const OPPONENTS: [Opponent; 4] = [Opponent::Easy, Opponent::Medium, Opponent::Hard, Opponent::Friend];

/// How many games red won, yellow won, and nobody won.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub red: u32,
    pub yellow: u32,
    pub draws: u32,
}

/// A score for each opponent, in the order of OPPONENTS: tally[opponent as usize].
pub type Tally = [Score; 4];

/// The latest disc and its column.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastMove {
    pub col: usize,
    pub disc: Disc,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameState {
    /// 1: you play red against the computer. 2: two people take turns.
    pub players: u8,
    pub level: Level,
    pub board: Board,
    /// The latest disc and its column, or None at the start.
    pub last_move: Option<LastMove>,
    pub tally: Tally,
}
