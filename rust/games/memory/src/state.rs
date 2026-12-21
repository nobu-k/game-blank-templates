//! Puts the step functions together into a game that can be played.
//! Every function here that needs a step function takes the rules: the
//! table of step functions.

use std::collections::BTreeMap;

use kit::Random;

use crate::Rules;
use crate::model::{Card, GameState, Status};

/// A shuffled set of face-down pairs for a table of size × size cards.
pub fn deal(rules: &Rules, size: usize, random: &mut Random) -> Vec<Card> {
    let pictures = (rules.make_pairs)(size * size / 2);
    let mut next = || random.next_f64();
    (rules.shuffle)(&pictures, &mut next).into_iter().map(|picture| Card { picture, status: Status::Down }).collect()
}

/// The cards turned over in the current turn.
pub fn face_up_cards(cards: &[Card]) -> Vec<Card> {
    cards.iter().filter(|card| card.status == Status::Up).copied().collect()
}

pub fn start_game(size: usize, cards: Vec<Card>, best: BTreeMap<usize, u32>) -> GameState {
    GameState { size, cards, flips: 0, best, is_record: false }
}

pub fn flip(rules: &Rules, state: &GameState, index: usize) -> GameState {
    if index >= state.cards.len() || !(rules.can_flip)(&state.cards, index) {
        return state.clone();
    }
    let mut cards = state.cards.clone();
    cards[index].status = Status::Up;
    GameState { cards, flips: state.flips + 1, ..state.clone() }
}

pub fn end_turn(rules: &Rules, state: &GameState) -> GameState {
    if face_up_cards(&state.cards).len() < 2 {
        return state.clone();
    }
    let cards = (rules.end_turn)(state.cards.clone());
    if !(rules.is_won)(&cards) {
        return GameState { cards, ..state.clone() };
    }
    let before = state.best.get(&state.size).copied();
    let best = (rules.best_after)(before, (rules.turns_taken)(state.flips));
    let mut scores = state.best.clone();
    match best {
        Some(turns) => scores.insert(state.size, turns),
        None => scores.remove(&state.size),
    };
    GameState { cards, best: scores, is_record: best != before, ..state.clone() }
}

pub fn new_game(rules: &Rules, state: &GameState, size: usize, random: &mut Random) -> GameState {
    start_game(size, deal(rules, size, random), state.best.clone())
}
