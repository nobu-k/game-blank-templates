//! The rules of Twenty-One as small functions, in the order in which the
//! exercises in learn/twentyone build them up. Each is the solution to one
//! exercise.

use crate::model::{Card, Outcome, SUITS};

/// A new deck: every rank from 1 (ace) to 13 (king) in every suit, 52 cards.
pub fn new_deck() -> Vec<Card> {
    let mut deck = Vec::new();
    for suit in SUITS {
        for rank in 1..=13 {
            deck.push(Card { rank, suit });
        }
    }
    deck
}

/// What the corners of a card show: A, 2 to 10, J, Q or K.
pub fn card_label(card: Card) -> String {
    match card.rank {
        1 => "A".to_string(),
        11 => "J".to_string(),
        12 => "Q".to_string(),
        13 => "K".to_string(),
        rank => rank.to_string(),
    }
}

/// A new Vec with the same cards in a random order: the Fisher-Yates shuffle.
pub fn shuffle(deck: &[Card], random: &mut dyn FnMut() -> f64) -> Vec<Card> {
    let mut result = deck.to_vec();
    for i in (1..result.len()).rev() {
        let j = (random() * (i + 1) as f64) as usize;
        result.swap(i, j);
    }
    result
}

/// What a card is worth: an ace 1, a number card its number, J, Q and K 10.
pub fn card_value(card: Card) -> u32 {
    card.rank.min(10)
}

/// The total of a hand, where one ace counts 11 if that doesn't take it over 21.
pub fn hand_value(cards: &[Card]) -> u32 {
    let mut total = 0;
    for card in cards {
        total += card_value(*card);
    }
    let has_ace = cards.iter().any(|card| card.rank == 1);
    if has_ace && total + 10 <= 21 {
        total += 10;
    }
    total
}

/// Whether a hand is over 21, which loses.
pub fn is_bust(cards: &[Card]) -> bool {
    hand_value(cards) > 21
}

/// Whether a hand is twenty-one with its first two cards.
pub fn is_natural(cards: &[Card]) -> bool {
    cards.len() == 2 && hand_value(cards) == 21
}

/// Whether the dealer takes another card: below 17 it must, from 17 on it stands.
pub fn dealer_should_hit(cards: &[Card]) -> bool {
    hand_value(cards) < 17
}

/// How the round ends for you, with your cards and the dealer's.
pub fn outcome(player: &[Card], dealer: &[Card]) -> Outcome {
    if is_bust(player) {
        return Outcome::Lose;
    }
    if is_natural(player) && !is_natural(dealer) {
        return Outcome::Natural;
    }
    if is_bust(dealer) {
        return Outcome::Win;
    }
    let mine = hand_value(player);
    let theirs = hand_value(dealer);
    if mine > theirs {
        Outcome::Win
    } else if mine < theirs {
        Outcome::Lose
    } else {
        Outcome::Push
    }
}

/// The chips a round wins, or loses when below 0. A natural pays 3 to 2,
/// rounded down to whole chips.
pub fn payout(bet: i32, result: Outcome) -> i32 {
    match result {
        Outcome::Natural => bet * 3 / 2,
        Outcome::Win => bet,
        Outcome::Lose => -bet,
        Outcome::Push => 0,
    }
}
