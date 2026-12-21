//! The shapes of Mancala's data, and the numbers that define the game.

/// Pits on each side of the board.
pub const PITS: usize = 6;

/// Stones in every pit at the start.
pub const START_STONES: u32 = 4;

/// Green sits at the bottom and begins. With 1 player, you are green.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Player {
    Green,
    Purple,
}

pub const PLAYERS: [Player; 2] = [Player::Green, Player::Purple];

/// How many stones lie in each pit and store, by number. Stones go round
/// counter-clockwise, so the numbers do too:
///
/// ```text
///         12  11  10   9   8   7      purple's pits
///     13                           6
///          0   1   2   3   4   5      green's pits
/// ```
///
/// 6 is green's store, on the right, and 13 is purple's, on the left.
pub type Board = [u32; 14];

/// A board after sowing, and the pit or store where the last stone landed.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Sowing {
    pub board: Board,
    pub last: usize,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Level {
    Easy,
    Medium,
}

pub const LEVELS: [Level; 2] = [Level::Easy, Level::Medium];

/// One game in play.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct GameState {
    pub board: Board,
    /// Whose turn it is.
    pub turn: Player,
}

/// What one move did, for the line under the board.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Move {
    pub player: Player,
    /// The pit the stones came from.
    pub pit: usize,
    /// How many stones were sown.
    pub stones: u32,
    /// Where the last stone landed.
    pub last: usize,
    /// The player sows again.
    pub again: bool,
    /// Stones that a capture put in the player's store.
    pub captured: u32,
    /// Stones left in the pits that went to the stores when the game ended.
    pub swept: u32,
}

/// What a picture of a move shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FrameKind {
    /// The stones are picked up.
    Pick,
    /// One more stone dropped.
    Drop,
    Capture,
    /// The stones left go to the stores at the end.
    Sweep,
}

/// One picture of a move being played.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Frame {
    pub kind: FrameKind,
    pub board: Board,
    /// Where the hand is: the pit picked, or where the latest stone landed.
    pub hand: usize,
    /// Stones still in the hand.
    pub holding: u32,
    /// The pits that a capture or a sweep empties.
    pub taken: Vec<usize>,
}

/// What the window keeps track of: the options, the game, and how it got there.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Match {
    /// 1: you play green against the computer. 2: two people take turns.
    pub players: u8,
    pub level: Level,
    pub game: GameState,
    pub last_move: Option<Move>,
    /// The pictures of the latest move, played one after the other.
    pub frames: Vec<Frame>,
    /// The picture showing now. Once it reaches frames.len(), the move is shown.
    pub frame: usize,
}
