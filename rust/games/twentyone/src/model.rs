//! The shapes of Twenty-One's data, and the numbers that define the game.

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Suit {
    Spades,
    Hearts,
    Diamonds,
    Clubs,
}

pub const SUITS: [Suit; 4] = [Suit::Spades, Suit::Hearts, Suit::Diamonds, Suit::Clubs];

/// A playing card. rank is 1 for an ace, 2 to 10 for the number cards, and
/// 11, 12 and 13 for a jack, a queen and a king.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Card {
    pub rank: u32,
    pub suit: Suit,
}

/// How a round ended for you. Natural is a win with twenty-one in your first
/// two cards, which pays more than a plain Win. Push is a tie.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    Natural,
    Win,
    Push,
    Lose,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Phase {
    /// Waiting for a deal, before the first round or after one ended.
    Ready,
    /// Your turn: hit or stand.
    Player,
    /// The dealer's turn: drawing one card at a time.
    Dealer,
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub chips: i32,
    /// What the next or current round is played for.
    pub bet: i32,
    /// The bet you picked. bet goes down to what you can pay, and back up when you can.
    pub picked_bet: i32,
    /// The cards still to deal, the top card first.
    pub deck: Vec<Card>,
    /// Your cards and the dealer's, in the order they were dealt.
    pub player: Vec<Card>,
    pub dealer: Vec<Card>,
    pub phase: Phase,
    /// How the last round ended, or None before the first one and during a round.
    pub result: Option<Outcome>,
    /// The chips the last round won, or lost when below 0.
    pub won: i32,
    /// The most chips in this game.
    pub peak: i32,
    /// The most chips in any game, which the app saves.
    pub best: i32,
    /// best when this game started, to tell whether it set a new one.
    pub best_before: i32,
    /// Goes up with every deal, so the app can tell this round's cards from the last one's.
    pub round: u32,
}

pub const START_CHIPS: i32 = 100;
pub const BETS: [i32; 5] = [5, 10, 15, 20, 25];
pub const MIN_BET: i32 = BETS[0];
pub const DEFAULT_BET: i32 = 10;

/// How long the dealer waits before each card, in seconds.
pub const DEALER_PAUSE: f32 = 0.75;
/// The time between two cards of the deal, in seconds.
pub const DEAL_GAP: f32 = 0.17;
