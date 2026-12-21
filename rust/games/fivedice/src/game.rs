//! The logic of Five Dice as small functions, in the order in which the
//! exercises in learn/fivedice build them up. Each is the solution to one exercise.

use crate::model::{BONUS_AT, CATEGORIES, Category, Sheet, UPPER};

/// New dice: a kept die shows the same face, every other one a random face from 1 to 6.
pub fn roll_dice(dice: &[u32], kept: &[bool], random: &mut dyn FnMut() -> f64) -> Vec<u32> {
    dice.iter().enumerate().map(|(index, &die)| if kept[index] { die } else { (random() * 6.0) as u32 + 1 }).collect()
}

/// How many dice show each face: counts[face] for faces 1 to 6, and counts[0] is 0.
pub fn count_faces(dice: &[u32]) -> [u32; 7] {
    let mut counts = [0; 7];
    for &die in dice {
        counts[die as usize] += 1;
    }
    counts
}

/// The faces of all the dice added up.
pub fn sum_of_dice(dice: &[u32]) -> u32 {
    let mut sum = 0;
    for &die in dice {
        sum += die;
    }
    sum
}

/// What Ones to Sixes score: the dice that show face, added up.
pub fn upper_score(dice: &[u32], face: u32) -> u32 {
    count_faces(dice)[face as usize] * face
}

/// Whether at least n dice show the same face.
pub fn has_of_a_kind(counts: &[u32], n: u32) -> bool {
    counts.iter().any(|&count| count >= n)
}

/// Whether the dice are three of one face and two of another.
pub fn is_full_house(counts: &[u32]) -> bool {
    counts.contains(&3) && counts.contains(&2)
}

/// The most faces in a row that the dice show, such as 4 for 3 1 4 2 6.
pub fn longest_run(dice: &[u32]) -> u32 {
    let mut run = 0;
    let mut longest = 0;
    for face in 1..=6 {
        run = if dice.contains(&face) { run + 1 } else { 0 };
        longest = longest.max(run);
    }
    longest
}

/// What the dice would score in a category.
pub fn score_for(category: Category, dice: &[u32]) -> u32 {
    let counts = count_faces(dice);
    match category {
        Category::Ones => upper_score(dice, 1),
        Category::Twos => upper_score(dice, 2),
        Category::Threes => upper_score(dice, 3),
        Category::Fours => upper_score(dice, 4),
        Category::Fives => upper_score(dice, 5),
        Category::Sixes => upper_score(dice, 6),
        Category::Chance => sum_of_dice(dice),
        Category::ThreeKind if has_of_a_kind(&counts, 3) => sum_of_dice(dice),
        Category::FourKind if has_of_a_kind(&counts, 4) => sum_of_dice(dice),
        Category::FullHouse if is_full_house(&counts) => 25,
        Category::SmallStraight if longest_run(dice) >= 4 => 30,
        Category::LargeStraight if longest_run(dice) == 5 => 40,
        Category::FiveKind if has_of_a_kind(&counts, 5) => 50,
        _ => 0,
    }
}

/// 35 points when Ones to Sixes add up to 63 or more, otherwise 0.
pub fn upper_bonus(sheet: &Sheet) -> u32 {
    let mut total = 0;
    for category in UPPER {
        total += sheet.get(&category).copied().unwrap_or(0);
    }
    if total >= BONUS_AT { 35 } else { 0 }
}

/// Every score on the sheet added up, with the bonus.
pub fn total_score(sheet: &Sheet) -> u32 {
    let mut total = upper_bonus(sheet);
    for category in CATEGORIES {
        total += sheet.get(&category).copied().unwrap_or(0);
    }
    total
}
