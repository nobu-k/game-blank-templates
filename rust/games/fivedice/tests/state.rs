//! The game put together from the finished functions, as on the web.

use fivedice::model::{CATEGORIES, Category, DICE_COUNT, GameState, Sheet};
use fivedice::{SOLUTION, state};

/// A random() that gives each of values in turn.
fn sequence(values: &[f64]) -> impl FnMut() -> f64 + '_ {
    let mut next = 0;
    move || {
        let value = values[next % values.len()];
        next += 1;
        value
    }
}

fn rolled(dice: [u32; 5], rolls: u32) -> GameState {
    GameState { dice: dice.to_vec(), rolls, ..state::start_game(0, 0) }
}

/// A sheet with every row scored but chance.
fn all_but_chance(score: u32) -> Sheet {
    CATEGORIES.iter().filter(|&&category| category != Category::Chance).map(|&category| (category, score)).collect()
}

#[test]
fn a_new_game_waits_for_the_first_roll() {
    let state = state::start_game(120, 0);
    assert_eq!((state.dice.len(), state.rolls, state.best, state.best_before), (DICE_COUNT, 0, 120, 120));
    assert!(state.sheet.is_empty());
    assert!(state::can_roll(&state));
    assert!(!state::can_keep(&state));
    assert!(!state::can_score(&state, Category::Chance));
    assert_eq!(state::turn_number(&state.sheet), 1);
}

#[test]
fn rolling_three_times_ends_the_rolls() {
    let mut game = state::start_game(0, 0);
    for roll in 1..=3 {
        game = state::roll(&SOLUTION, &game, &mut || 0.5);
        assert_eq!((game.rolls, game.roll_count), (roll, roll));
        assert_eq!(game.dice, vec![4; 5]);
    }
    assert!(!state::can_roll(&game));
    assert!(!state::can_keep(&game));
    assert_eq!(state::roll(&SOLUTION, &game, &mut || 0.0), game);
}

#[test]
fn kept_dice_stay_and_are_not_thrown_again() {
    let game = state::roll(&SOLUTION, &state::start_game(0, 0), &mut sequence(&[0.0, 0.2, 0.4, 0.6, 0.8]));
    assert_eq!(game.dice, vec![1, 2, 3, 4, 5]);
    let game = state::keep(&state::keep(&game, 1), 3);
    assert_eq!(game.kept, vec![false, true, false, true, false]);
    let game = state::roll(&SOLUTION, &game, &mut || 0.99);
    assert_eq!(game.dice, vec![6, 2, 6, 4, 6]);
    assert_eq!(game.rolled_at, [2, 1, 2, 1, 2]);
    // Kept dice stay kept, and keeping one again lets it roll.
    assert_eq!(state::keep(&game, 1).kept, vec![false, false, false, true, false]);
    assert_eq!(state::keep(&game, 9), game);
}

#[test]
fn dice_cant_be_kept_before_the_first_roll_or_after_the_last() {
    let game = state::start_game(0, 0);
    assert_eq!(state::keep(&game, 0), game);
    let last = rolled([1, 2, 3, 4, 5], 3);
    assert_eq!(state::keep(&last, 0), last);
}

#[test]
fn scoring_writes_the_row_and_starts_the_next_turn() {
    let game = state::keep(&rolled([2, 5, 2, 5, 5], 1), 0);
    let game = state::score(&SOLUTION, &game, Category::FullHouse);
    assert_eq!(game.sheet.get(&Category::FullHouse), Some(&25));
    assert_eq!((game.rolls, game.last), (0, Some(Category::FullHouse)));
    assert_eq!(game.kept, vec![false; 5]);
    assert_eq!(state::turn_number(&game.sheet), 2);
    // A row is scored once.
    let again = GameState { rolls: 1, ..game.clone() };
    assert_eq!(state::score(&SOLUTION, &again, Category::FullHouse), again);
    // No row before the first roll.
    assert_eq!(state::score(&SOLUTION, &game, Category::Chance), game);
}

#[test]
fn the_last_row_ends_the_game_and_sets_the_best() {
    let game = GameState { sheet: all_but_chance(5), best: 40, best_before: 40, ..rolled([6, 6, 6, 6, 6], 2) };
    let over = state::score(&SOLUTION, &game, Category::Chance);
    assert!(state::is_over(&over));
    assert!(!state::can_roll(&over));
    assert_eq!(over.best, 12 * 5 + 30);
    assert_eq!(state::turn_number(&over.sheet), 13);
    let low = GameState { sheet: all_but_chance(0), best: 500, ..game };
    assert_eq!(state::score(&SOLUTION, &low, Category::Chance).best, 500);
}

#[test]
fn a_new_game_keeps_the_best_and_counts_rolls_on() {
    let game = GameState { best: 200, roll_count: 17, ..rolled([1, 1, 1, 1, 1], 2) };
    let next = state::new_game(&game);
    assert_eq!((next.best, next.best_before, next.roll_count, next.rolls), (200, 200, 17, 0));
    assert!(next.sheet.is_empty());
}

#[test]
fn the_bonus_progress_counts_ones_to_sixes() {
    let sheet: Sheet = [(Category::Ones, 3), (Category::Sixes, 24), (Category::Chance, 20)].into_iter().collect();
    assert_eq!(state::upper_sum(&sheet), 27);
    assert!(!state::is_upper_done(&sheet));
}

#[test]
fn the_tray_names_what_the_dice_make() {
    assert_eq!(state::made_of(&SOLUTION, &[2, 5, 2, 5, 5]), vec!["Three of a kind", "Full house"]);
    assert_eq!(state::made_of(&SOLUTION, &[6, 2, 5, 3, 4]), vec!["Small straight", "Large straight"]);
    assert_eq!(state::made_of(&SOLUTION, &[4, 4, 4, 4, 4]), vec!["Three of a kind", "Four of a kind", "Five of a kind"]);
    assert!(state::made_of(&SOLUTION, &[1, 2, 2, 4, 6]).is_empty());
}

#[test]
fn the_best_is_read_from_whatever_was_stored() {
    assert_eq!(state::read_best(None), 0);
    assert_eq!(state::read_best(Some(-5)), 0);
    assert_eq!(state::read_best(Some(231)), 231);
}
