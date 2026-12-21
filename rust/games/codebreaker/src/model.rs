//! The shapes of Code Breaker's data, and the numbers that define the game.

/// Pegs in a code, and in every guess.
pub const CODE_LENGTH: usize = 4;
/// Colors to choose from: 0 is red, 1 yellow, 2 blue, 3 green, 4 purple and 5 white.
pub const COLORS: usize = 6;
/// Guesses before the game is lost.
pub const MAX_GUESSES: usize = 10;

/// A code or a guess: its color numbers from left to right, such as vec![0, 2, 2, 5].
pub type Code = Vec<usize>;

/// What the game says about a guess.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Answer {
    /// Pegs of a right color in the right place.
    pub right_place: usize,
    /// Pegs of a right color in the wrong place.
    pub wrong_place: usize,
}

/// A guess that was checked, and the game's answer to it.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Turn {
    pub guess: Code,
    pub answer: Answer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Lost,
    /// The player asked to see the code.
    GaveUp,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct GameState {
    /// The hidden code.
    pub code: Code,
    /// Every checked guess, oldest first.
    pub history: Vec<Turn>,
    /// The pegs picked so far for the next guess.
    pub guess: Code,
    pub status: Status,
    /// The fewest guesses a game was won in, or None before the first win.
    pub best: Option<u32>,
    /// Whether this game was won with a new best.
    pub is_record: bool,
    /// Goes up with every new game, so the screen can tell its pegs from the last game's.
    pub round: u32,
}
