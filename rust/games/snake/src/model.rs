//! The shapes of Snake's data, and the numbers that define the game.

pub const COLS: i32 = 20;
pub const ROWS: i32 = 15;

/// A position on the board. Column 0 is on the left, row 0 at the top.
/// They can be negative or too big: then the cell is off the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Cell {
    pub col: i32,
    pub row: i32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Direction {
    Up,
    Down,
    Left,
    Right,
}

/// The cells the snake is on, head first and tail last.
pub type Snake = Vec<Cell>;

/// Where every game starts: in the middle row, heading right.
pub const START_SNAKE: [Cell; 3] = [Cell { col: 5, row: 7 }, Cell { col: 4, row: 7 }, Cell { col: 3, row: 7 }];
pub const START_DIRECTION: Direction = Direction::Right;

/// How many key presses can wait for the snake's next moves.
pub const MAX_TURNS: usize = 3;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    /// Waiting for the first key press.
    Ready,
    /// Moving.
    Playing,
    /// Stopped, and can go on.
    Paused,
    /// Ended, see `ending`.
    Over,
}

/// Why a game ended: the snake hit a wall or itself, or it fills the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    Wall,
    Itself,
    Full,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub snake: Snake,
    /// The way the snake went on its last move.
    pub direction: Direction,
    /// Turns asked for that the snake hasn't made yet, oldest first.
    pub turns: Vec<Direction>,
    /// Only None when the snake fills the whole board.
    pub food: Option<Cell>,
    pub score: u32,
    pub best: u32,
    pub status: Status,
    /// Seconds since the snake last moved.
    pub wait: f64,
    pub ending: Option<Ending>,
    /// Whether this game ended with a new best score.
    pub is_record: bool,
    /// Counts the games played, so the screen knows when a new snake starts.
    pub round: u32,
}
