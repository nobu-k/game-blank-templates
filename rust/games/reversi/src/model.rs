//! The shapes of Reversi's data, and the numbers that define the game.

/// The board has SIZE rows and SIZE columns.
pub const SIZE: usize = 8;

/// Yellow plays round discs and goes first. Purple plays rings.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    Yellow,
    Purple,
}

pub const PLAYERS: [Player; 2] = [Player::Yellow, Player::Purple];

/// What a square holds: Some(player) for a player's disc, or None while it's empty.
pub type Square = Option<Player>;

/// Rows from top to bottom, each an array of squares from left to right, so
/// the square at a cell is board[row][col].
pub type Board = [[Square; SIZE]; SIZE];

pub const EMPTY_BOARD: Board = [[None; SIZE]; SIZE];

/// A position on the board. Column 0 is on the left, row 0 at the top.
/// They can be negative or too big: then the cell is off the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

/// One step across the board: how many columns to the right and how many
/// rows down it goes. Direction { col: 1, row: 0 } is one square to the
/// right, and Direction { col: 0, row: -1 } one square up.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Direction {
    pub col: i32,
    pub row: i32,
}

/// The eight ways to go from a square: up, down, sideways and diagonally.
pub const DIRECTIONS: [Direction; 8] = [
    Direction { col: 0, row: -1 },  // up
    Direction { col: 1, row: -1 },  // up and to the right
    Direction { col: 1, row: 0 },   // right
    Direction { col: 1, row: 1 },   // down and to the right
    Direction { col: 0, row: 1 },   // down
    Direction { col: -1, row: 1 },  // down and to the left
    Direction { col: -1, row: 0 },  // left
    Direction { col: -1, row: -1 }, // up and to the left
];

/// How many discs each player has on the board.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct DiscCounts {
    pub yellow: usize,
    pub purple: usize,
}

impl DiscCounts {
    pub fn of(&self, player: Player) -> usize {
        match player {
            Player::Yellow => self.yellow,
            Player::Purple => self.purple,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

pub const LEVELS: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

/// A move that was played, and the discs it flipped.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Move {
    pub player: Player,
    pub cell: Cell,
    pub flipped: Vec<Cell>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameState {
    /// 1: you play yellow against the computer. 2: two people take turns.
    pub players: u8,
    pub level: Level,
    pub board: Board,
    /// Whose turn it is, or None once the game is over.
    pub turn: Option<Player>,
    /// The latest move, or None at the start.
    pub last_move: Option<Move>,
    /// Who had no move and had to pass right after the latest move, if anyone.
    pub passed: Option<Player>,
}
