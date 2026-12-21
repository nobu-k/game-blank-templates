//! The shapes of Tic-Tac-Toe's data, and the numbers that define the game.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Mark {
    X,
    O,
}

/// The nine squares row by row, starting at the top left, so board[4] is the
/// center. Each square holds Some(mark), or None while it's empty.
pub type Board = [Option<Mark>; 9];

/// The numbers of three squares in a row, a column or a diagonal.
pub type Line = [usize; 3];

/// Every way to get three in a row.
pub const LINES: [Line; 8] = [[0, 1, 2], [3, 4, 5], [6, 7, 8], [0, 3, 6], [1, 4, 7], [2, 5, 8], [0, 4, 8], [2, 4, 6]];

pub const EMPTY_BOARD: Board = [None; 9];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
    Hard,
}

pub const LEVELS: [Level; 3] = [Level::Easy, Level::Medium, Level::Hard];

/// Who X plays against: the computer at one of its levels, or a friend.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Opponent {
    Easy,
    Medium,
    Hard,
    Friend,
}

pub const OPPONENTS: [Opponent; 4] = [Opponent::Easy, Opponent::Medium, Opponent::Hard, Opponent::Friend];

/// How many games X won, O won, and nobody won.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Score {
    pub x: u32,
    pub o: u32,
    pub draws: u32,
}

/// A score for each opponent, in the order of OPPONENTS: tally[opponent as usize].
pub type Tally = [Score; 4];

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameState {
    /// 1: you play X against the computer. 2: two people take turns.
    pub players: u8,
    pub level: Level,
    pub board: Board,
    /// The square that got the latest mark, or None at the start.
    pub last_move: Option<usize>,
    pub tally: Tally,
}
