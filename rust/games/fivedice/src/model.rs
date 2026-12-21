//! The shapes of Five Dice's data, and the numbers that define the game.

use std::collections::BTreeMap;

/// One row of the score sheet.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Category {
    Ones,
    Twos,
    Threes,
    Fours,
    Fives,
    Sixes,
    ThreeKind,
    FourKind,
    FullHouse,
    SmallStraight,
    LargeStraight,
    FiveKind,
    Chance,
}

impl Category {
    /// What the sheet calls the row.
    pub fn name(self) -> &'static str {
        match self {
            Category::Ones => "Ones",
            Category::Twos => "Twos",
            Category::Threes => "Threes",
            Category::Fours => "Fours",
            Category::Fives => "Fives",
            Category::Sixes => "Sixes",
            Category::ThreeKind => "Three of a kind",
            Category::FourKind => "Four of a kind",
            Category::FullHouse => "Full house",
            Category::SmallStraight => "Small straight",
            Category::LargeStraight => "Large straight",
            Category::FiveKind => "Five of a kind",
            Category::Chance => "Chance",
        }
    }
}

/// The top half of the sheet: one row for each face.
pub const UPPER: [Category; 6] = [Category::Ones, Category::Twos, Category::Threes, Category::Fours, Category::Fives, Category::Sixes];

/// The bottom half of the sheet: the combinations.
pub const LOWER: [Category; 7] =
    [Category::ThreeKind, Category::FourKind, Category::FullHouse, Category::SmallStraight, Category::LargeStraight, Category::FiveKind, Category::Chance];

/// Every row of the score sheet, top to bottom.
pub const CATEGORIES: [Category; 13] = [
    Category::Ones,
    Category::Twos,
    Category::Threes,
    Category::Fours,
    Category::Fives,
    Category::Sixes,
    Category::ThreeKind,
    Category::FourKind,
    Category::FullHouse,
    Category::SmallStraight,
    Category::LargeStraight,
    Category::FiveKind,
    Category::Chance,
];

/// The scores written on the sheet so far. A category that hasn't been scored
/// yet isn't in it: sheet.get(&Category::FullHouse) is None until then.
pub type Sheet = BTreeMap<Category, u32>;

pub const DICE_COUNT: usize = 5;
pub const ROLLS_PER_TURN: u32 = 3;
/// One turn for every row of the sheet.
pub const TURNS: usize = CATEGORIES.len();
/// Ones to Sixes earn a bonus when they add up to this or more.
pub const BONUS_AT: u32 = 63;

/// How long the dice tumble before they land, in seconds.
pub const TUMBLE_TIME: f32 = 0.52;

#[derive(Clone, Debug, PartialEq)]
pub struct GameState {
    /// The faces of the dice from left to right, each from 1 to 6.
    pub dice: Vec<u32>,
    /// For each die, whether you keep it when you roll again.
    pub kept: Vec<bool>,
    /// How often the dice were rolled this turn: 0 before the first roll.
    pub rolls: u32,
    pub sheet: Sheet,
    /// The category scored last, or None before the first one.
    pub last: Option<Category>,
    /// The highest total of any game, which the app saves.
    pub best: u32,
    /// best when this game started, to tell whether it set a new one.
    pub best_before: u32,
    /// Goes up with every roll, so the app can tell which dice to animate.
    pub roll_count: u32,
    /// For each die, the roll_count of the roll that last threw it.
    pub rolled_at: [u32; DICE_COUNT],
}
