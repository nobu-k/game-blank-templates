//! The data of Towers: pegs, moves and the state of a game. No logic here.

use std::collections::BTreeMap;

/// The discs on one peg, from the bottom up. Each disc is its size: 1 is the smallest.
pub type Peg = Vec<u32>;

/// The three pegs, from left to right.
pub type Pegs = Vec<Peg>;

/// Take the top disc of peg from and put it on peg to. Pegs are numbered 0, 1 and 2 from the left.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub from: usize,
    pub to: usize,
}

/// How many discs a game can have.
pub const SIZES: [u32; 5] = [3, 4, 5, 6, 7];
pub const SIZE_NAMES: [&str; 5] = ["3", "4", "5", "6", "7"];
pub const DEFAULT_SIZE: u32 = 4;

pub const PEG_NAMES: [&str; 3] = ["left", "middle", "right"];

/// How long Watch takes over each move, in seconds: quicker for taller towers.
pub fn watch_seconds(size: u32) -> f32 {
    match size {
        0..=3 => 0.7,
        4 => 0.55,
        5 => 0.42,
        6 => 0.32,
        _ => 0.24,
    }
}

/// When the disc comes down on its new peg, as a share of a move's time after it went up.
pub const DROP_AT: f32 = 0.4;

/// What the last click, key or drag did, for the line under the board.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event {
    Lifted { peg: usize },
    Moved { from: usize, to: usize, disc: u32, is_dragged: bool },
    PutBack { peg: usize },
    Refused { from: usize, to: usize },
    Empty { peg: usize },
    /// A click on the board after Watch finished: the game was the solver's.
    Busy,
}

/// How Watch ended.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ending {
    /// The whole tower is on the right peg.
    Solved,
    /// The plan ran out before that.
    Unsolved,
    /// The next move in the plan isn't allowed.
    Refused,
}

/// The solver playing its plan, one move after another.
#[derive(Clone, Debug, PartialEq)]
pub struct Watch {
    pub plan: Vec<Move>,
    /// How many moves of the plan are done.
    pub done: usize,
    /// Seconds since the last thing happened.
    pub seconds: f32,
    pub is_paused: bool,
    pub ending: Option<Ending>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub size: u32,
    pub pegs: Pegs,
    /// The peg whose top disc is up in the air.
    pub lifted: Option<usize>,
    pub moves: u32,
    /// The fewest moves of a finished game, for each number of discs.
    pub best: BTreeMap<u32, u32>,
    /// Whether this game set a new best.
    pub is_record: bool,
    pub last: Option<Event>,
    pub watch: Option<Watch>,
    /// Counts the games, so the discs of a new one drop in afresh.
    pub round: u32,
}
