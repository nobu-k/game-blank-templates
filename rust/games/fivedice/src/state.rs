//! Puts the step functions together into a game that can be played.
//! Every function here that uses a rule takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{CATEGORIES, Category, DICE_COUNT, GameState, ROLLS_PER_TURN, Sheet, TURNS, UPPER};

pub fn start_game(best: u32, roll_count: u32) -> GameState {
    GameState {
        dice: vec![1; DICE_COUNT],
        kept: vec![false; DICE_COUNT],
        rolls: 0,
        sheet: Sheet::new(),
        last: None,
        best,
        best_before: best,
        roll_count,
        rolled_at: [roll_count; DICE_COUNT],
    }
}

pub fn is_scored(sheet: &Sheet, category: Category) -> bool {
    sheet.contains_key(&category)
}

/// Whether every row of the sheet has a score, which ends the game.
pub fn is_over(state: &GameState) -> bool {
    CATEGORIES.iter().all(|&category| is_scored(&state.sheet, category))
}

pub fn can_roll(state: &GameState) -> bool {
    !is_over(state) && state.rolls < ROLLS_PER_TURN
}

/// Dice can be kept between the first roll and the last.
pub fn can_keep(state: &GameState) -> bool {
    state.rolls > 0 && state.rolls < ROLLS_PER_TURN
}

pub fn can_score(state: &GameState, category: Category) -> bool {
    state.rolls > 0 && !is_scored(&state.sheet, category)
}

/// The turn being played, from 1 to 13.
pub fn turn_number(sheet: &Sheet) -> usize {
    (CATEGORIES.iter().filter(|&&category| is_scored(sheet, category)).count() + 1).min(TURNS)
}

/// Ones to Sixes added up, to show how close the bonus is.
pub fn upper_sum(sheet: &Sheet) -> u32 {
    UPPER.iter().filter_map(|category| sheet.get(category)).fold(0, |sum, &score| sum.saturating_add(score))
}

/// Whether all of Ones to Sixes have a score.
pub fn is_upper_done(sheet: &Sheet) -> bool {
    UPPER.iter().all(|&category| is_scored(sheet, category))
}

/// Whether the die at index is kept, however many flags an unfinished step left.
pub fn is_kept(state: &GameState, index: usize) -> bool {
    state.kept.get(index).copied().unwrap_or(false)
}

pub fn roll(rules: &Rules, state: &GameState, random: &mut dyn FnMut() -> f64) -> GameState {
    if !can_roll(state) {
        return state.clone();
    }
    let roll_count = state.roll_count + 1;
    // One kept flag for every die, however many dice an unfinished step gave.
    let kept: Vec<bool> = (0..state.dice.len()).map(|index| is_kept(state, index)).collect();
    let mut rolled_at = state.rolled_at;
    for (index, at) in rolled_at.iter_mut().enumerate() {
        if !kept.get(index).copied().unwrap_or(false) {
            *at = roll_count;
        }
    }
    GameState { dice: (rules.roll_dice)(&state.dice, &kept, random), kept, rolls: state.rolls + 1, roll_count, rolled_at, ..state.clone() }
}

/// Keeps a die for the next roll, or lets it roll again.
pub fn keep(state: &GameState, index: usize) -> GameState {
    if !can_keep(state) || index >= state.dice.len() {
        return state.clone();
    }
    let mut kept: Vec<bool> = (0..state.kept.len().max(state.dice.len())).map(|each| is_kept(state, each)).collect();
    kept[index] = !kept[index];
    GameState { kept, ..state.clone() }
}

pub fn score(rules: &Rules, state: &GameState, category: Category) -> GameState {
    if !can_score(state, category) {
        return state.clone();
    }
    let mut sheet = state.sheet.clone();
    sheet.insert(category, (rules.score_for)(category, &state.dice));
    let after = GameState { sheet, rolls: 0, kept: vec![false; DICE_COUNT], last: Some(category), ..state.clone() };
    if !is_over(&after) {
        return after;
    }
    let total = (rules.total_score)(&after.sheet);
    GameState { best: state.best.max(total), ..after }
}

pub fn new_game(state: &GameState) -> GameState {
    start_game(state.best, state.roll_count)
}

/// The combinations the dice make, by the names on the sheet, for the tray under the dice.
pub fn made_of(rules: &Rules, dice: &[u32]) -> Vec<&'static str> {
    let counts = (rules.count_faces)(dice);
    let run = (rules.longest_run)(dice);
    [
        ((rules.has_of_a_kind)(&counts, 3), Category::ThreeKind),
        ((rules.has_of_a_kind)(&counts, 4), Category::FourKind),
        ((rules.is_full_house)(&counts), Category::FullHouse),
        (run >= 4, Category::SmallStraight),
        (run >= 5, Category::LargeStraight),
        ((rules.has_of_a_kind)(&counts, 5), Category::FiveKind),
    ]
    .into_iter()
    .filter(|(made, _)| *made)
    .map(|(_, category)| category.name())
    .collect()
}

/// The best total from what was stored, or 0.
pub fn read_best(stored: Option<i64>) -> u32 {
    stored.map_or(0, |best| best.clamp(0, i64::from(u32::MAX)) as u32)
}
