//! The shapes of Doubles' data, and the numbers that define the game.

/// The board is SIZE squares wide and SIZE squares high.
pub const SIZE: usize = 4;

/// The tile to make. After it, you can keep going.
pub const TARGET: u32 = 1024;

/// One row of the board, from left to right. A 0 is an empty square.
pub type Row = Vec<u32>;

/// The rows from top to bottom, so the number on a square is board[row][col].
pub type Board = Vec<Row>;

/// A square on the board. Row 0 is at the top, column 0 on the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub row: usize,
    pub col: usize,
}

/// The way an arrow key slides the tiles.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Left,
    Right,
    Up,
    Down,
}

impl Direction {
    pub const ALL: [Direction; 4] = [Direction::Left, Direction::Right, Direction::Up, Direction::Down];

    /// The word for it, as in "Slid left."
    pub fn name(self) -> &'static str {
        match self {
            Direction::Left => "left",
            Direction::Right => "right",
            Direction::Up => "up",
            Direction::Down => "down",
        }
    }
}

/// A row after its tiles have merged, and the points the merges are worth.
#[derive(Clone, Debug, PartialEq)]
pub struct MergedRow {
    pub row: Row,
    pub points: u32,
}

/// A board after a move, and the points the merges are worth.
#[derive(Clone, Debug, PartialEq)]
pub struct Moved {
    pub board: Board,
    pub points: u32,
}

/// A board and score as they were after one move.
#[derive(Clone, Debug, PartialEq)]
pub struct Turn {
    pub board: Board,
    pub score: u32,
    /// The way the tiles slid to make this board; None at the start of a game.
    pub direction: Option<Direction>,
    /// The square where the new tile appeared after the move, if one did.
    pub added: Option<Cell>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub best: u32,
    /// The best score as this game began, to tell whether it beat it.
    pub best_before: u32,
    /// The turn before the last move, for Undo. Only one move can be taken back.
    pub previous: Option<Turn>,
    pub present: Turn,
    /// Whether the player chose to play on after making the target tile.
    pub keep_going: bool,
    /// An arrow that changed nothing on the present turn, so the board can show that it tried.
    pub blocked: Option<Direction>,
    /// Whether the last change was an undo, to say so under the board.
    pub undone: bool,
    /// Counts the games, so the board can tell a new game from a move.
    pub round: u32,
}
