//! Puts the step functions together into a game that can be played.
//! Every function here that uses a rule takes the rules: the table of step functions.

use crate::Rules;
use crate::model::{BETS, Card, DEFAULT_BET, GameState, MIN_BET, Phase, START_CHIPS};

/// The highest bet you can pay, up to bet, or the lowest bet if you can pay none.
pub fn affordable_bet(bet: i32, chips: i32) -> i32 {
    BETS.into_iter().rev().find(|each| *each <= bet.min(chips)).unwrap_or(MIN_BET)
}

/// Whether you have too few chips left for another round.
pub fn is_over(state: &GameState) -> bool {
    state.phase == Phase::Ready && state.chips < MIN_BET
}

/// The dealer's cards you can see: the second one stays hidden during your turn.
pub fn visible_dealer_cards(state: &GameState) -> &[Card] {
    if state.phase == Phase::Player { &state.dealer[..state.dealer.len().min(1)] } else { &state.dealer }
}

/// The most chips from what was stored. You always start with START_CHIPS.
pub fn read_best(stored: Option<i64>) -> i32 {
    stored.map_or(START_CHIPS, |best| best.clamp(i64::from(START_CHIPS), i64::from(i32::MAX)) as i32)
}

pub fn start_game(rules: &Rules, best: i32, bet: i32, round: u32) -> GameState {
    GameState {
        chips: START_CHIPS,
        bet: affordable_bet(bet, START_CHIPS),
        picked_bet: bet,
        deck: (rules.new_deck)(),
        player: Vec::new(),
        dealer: Vec::new(),
        phase: Phase::Ready,
        result: None,
        won: 0,
        peak: START_CHIPS,
        best,
        best_before: best,
        round,
    }
}

/// A new game with the default bet.
pub fn first_game(rules: &Rules, best: i32) -> GameState {
    start_game(rules, best, DEFAULT_BET, 0)
}

/// Ends the round: works out who won and pays the bet.
fn settle(rules: &Rules, state: GameState) -> GameState {
    let result = (rules.outcome)(&state.player, &state.dealer);
    let won = (rules.payout)(state.bet, result);
    let chips = state.chips.saturating_add(won);
    GameState {
        phase: Phase::Ready,
        result: Some(result),
        won,
        chips,
        bet: affordable_bet(state.picked_bet, chips),
        peak: state.peak.max(chips),
        best: state.best.max(chips),
        ..state
    }
}

/// You stand: the dealer turns over the hidden card and maybe draws.
fn dealer_turn(rules: &Rules, state: GameState) -> GameState {
    let next = GameState { phase: Phase::Dealer, ..state };
    if (rules.dealer_should_hit)(&next.dealer) && !next.deck.is_empty() { next } else { settle(rules, next) }
}

/// After each of your cards: a bust ends the round, and 21 can't get better.
fn after_player_card(rules: &Rules, state: GameState) -> GameState {
    if (rules.is_bust)(&state.player) {
        return settle(rules, state);
    }
    if (rules.hand_value)(&state.player) == 21 {
        return dealer_turn(rules, state);
    }
    state
}

/// Starts a round with this deck: you, the dealer, you, then the dealer's hidden card.
pub fn deal_from(rules: &Rules, state: &GameState, deck: &[Card]) -> GameState {
    let mut player = Vec::new();
    let mut dealer = Vec::new();
    let mut rest = deck.iter().copied();
    for to_player in [true, false, true, false] {
        let Some(card) = rest.next() else { break };
        if to_player { player.push(card) } else { dealer.push(card) }
    }
    let next = GameState {
        deck: rest.collect(),
        player,
        dealer,
        phase: Phase::Player,
        result: None,
        won: 0,
        round: state.round + 1,
        ..state.clone()
    };
    // With a natural on either side, the round is over at once.
    if (rules.is_natural)(&next.player) || (rules.is_natural)(&next.dealer) {
        return settle(rules, next);
    }
    after_player_card(rules, next)
}

pub fn pick_bet(state: &GameState, bet: i32) -> GameState {
    if state.phase != Phase::Ready || !BETS.contains(&bet) || bet > state.chips {
        return state.clone();
    }
    GameState { bet, picked_bet: bet, ..state.clone() }
}

pub fn deal(rules: &Rules, state: &GameState, random: &mut dyn FnMut() -> f64) -> GameState {
    if state.phase != Phase::Ready || is_over(state) {
        return state.clone();
    }
    let deck = (rules.shuffle)(&(rules.new_deck)(), random);
    deal_from(rules, state, &deck)
}

pub fn hit(rules: &Rules, state: &GameState) -> GameState {
    if state.phase != Phase::Player || state.deck.is_empty() {
        return state.clone();
    }
    let mut next = state.clone();
    let card = next.deck.remove(0);
    next.player.push(card);
    after_player_card(rules, next)
}

pub fn stand(rules: &Rules, state: &GameState) -> GameState {
    if state.phase != Phase::Player {
        return state.clone();
    }
    dealer_turn(rules, state.clone())
}

/// The dealer's next card, which the app asks for after a pause.
pub fn dealer_draws(rules: &Rules, state: &GameState) -> GameState {
    if state.phase != Phase::Dealer {
        return state.clone();
    }
    let mut next = state.clone();
    if next.deck.is_empty() {
        return settle(rules, next);
    }
    let card = next.deck.remove(0);
    next.dealer.push(card);
    if (rules.dealer_should_hit)(&next.dealer) && !next.deck.is_empty() { next } else { settle(rules, next) }
}

pub fn new_game(rules: &Rules, state: &GameState) -> GameState {
    start_game(rules, state.best, state.picked_bet, state.round + 1)
}
