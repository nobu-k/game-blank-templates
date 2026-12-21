//! The shapes of Word Guess's data, and the numbers that define the game.

/// Wrong letters before the game is lost: one balloon for each.
pub const CHANCES: i32 = 7;

/// Every letter there is to guess, in the order of the keys on the screen.
pub const ALPHABET: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";

/// What masked_word shows in place of a letter that isn't found yet.
pub const BLANK: char = '_';

/// A word to guess, and its clue.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry {
    /// In capital letters, such as "BANANA".
    pub word: &'static str,
    /// What kind of thing it is, such as "Food".
    pub category: &'static str,
}

/// How the key for a letter looks: not tried yet, in the word, or not in it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LetterState {
    Unused,
    Right,
    Wrong,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub struct Streak {
    /// Games won in a row, up to now.
    pub current: u32,
    /// The longest streak so far.
    pub best: u32,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Status {
    Playing,
    Won,
    Lost,
}

/// What the line under the board talks about: the last thing that happened.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum News {
    Start,
    /// A new word was asked for in the middle of a streak.
    Skipped,
    Right(char),
    Wrong(char),
    Again(char),
}

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    pub entry: Entry,
    /// Every letter guessed in this game, oldest first.
    pub guessed: Vec<char>,
    pub status: Status,
    pub streak: Streak,
    /// Whether this game's win made a new best streak.
    pub is_record: bool,
    pub news: News,
    /// Goes up with every new game, so the screen can start its pictures afresh.
    pub round: u32,
}
