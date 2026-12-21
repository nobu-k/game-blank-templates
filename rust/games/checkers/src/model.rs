//! The shapes of Checkers' data, and the numbers that define the game.

/// The board has SIZE rows and SIZE columns.
pub const SIZE: usize = 8;

/// Yellow plays solid pieces, starts at the bottom and moves first. Blue plays
/// rings and starts at the top.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    Yellow,
    Blue,
}

pub const PLAYERS: [Player; 2] = [Player::Yellow, Player::Blue];

/// A piece on the board: whose it is, and whether it has been crowned king.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Piece {
    pub player: Player,
    pub is_king: bool,
}

/// What a square holds: Some(piece), or None while it's empty.
pub type Square = Option<Piece>;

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

/// One diagonal step across the board: how many columns to the right and how
/// many rows down it goes. Direction { col: 1, row: -1 } is up and to the right.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Direction {
    pub col: i32,
    pub row: i32,
}

/// A piece going from one square to another. A jump also says which square's
/// piece it jumps over and takes: captured is None for a move without a jump.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Move {
    pub from: Cell,
    pub to: Cell,
    pub captured: Option<Cell>,
}

/// How many pieces each player has on the board, kings included.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct PieceCounts {
    pub yellow: usize,
    pub blue: usize,
}

impl PieceCounts {
    pub fn of(&self, player: Player) -> usize {
        match player {
            Player::Yellow => self.yellow,
            Player::Blue => self.blue,
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
}

pub const LEVELS: [Level; 2] = [Level::Easy, Level::Medium];

/// After this many turns in a row without a capture, with only kings moving,
/// the game is a draw.
pub const DRAW_TURNS: u32 = 40;

/// The latest move, for the animations and the text under the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct LastMove {
    pub player: Player,
    pub mv: Move,
    /// The piece the move took, if it was a jump.
    pub taken: Option<Piece>,
    /// Whether the move made the piece a king.
    pub crowned: bool,
    /// How many moves the game has had, so that two moves alike still differ.
    pub count: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameState {
    /// 1: you play yellow against the computer. 2: two people take turns.
    pub players: u8,
    pub level: Level,
    pub board: Board,
    /// Whose turn it is.
    pub turn: Player,
    /// In the middle of a jump, the piece that must jump on.
    pub chain: Option<Cell>,
    /// The piece picked up to move, if any.
    pub picked: Option<Cell>,
    pub last_move: Option<LastMove>,
    /// Turns in a row without a capture in which a king moved.
    pub quiet_turns: u32,
}
