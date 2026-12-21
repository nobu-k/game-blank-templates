//! Cards written as text, such as "A♠ 10♥ K♦", for checks, tests and the line
//! under the table.

use crate::model::{Card, SUITS, Suit};

pub const LABELS: [&str; 13] = ["A", "2", "3", "4", "5", "6", "7", "8", "9", "10", "J", "Q", "K"];

pub fn symbol(suit: Suit) -> char {
    match suit {
        Suit::Spades => '♠',
        Suit::Hearts => '♥',
        Suit::Diamonds => '♦',
        Suit::Clubs => '♣',
    }
}

/// Cards from text such as "A♠ 10♥ K♦". Panics on anything else: it's for checks and tests.
pub fn cards_from(text: &str) -> Vec<Card> {
    text.split_whitespace()
        .map(|word| {
            let last = word.chars().last().unwrap_or(' ');
            let label = &word[..word.len() - last.len_utf8()];
            let rank = LABELS.iter().position(|each| *each == label);
            let suit = SUITS.into_iter().find(|suit| symbol(*suit) == last);
            match (rank, suit) {
                (Some(rank), Some(suit)) => Card { rank: rank as u32 + 1, suit },
                _ => panic!("not a card: {word}"),
            }
        })
        .collect()
}

/// A card as text, such as "Q♥". A rank that no card has the way Rust writes it, so odd results still show.
pub fn describe_card(card: &Card) -> String {
    match card.rank {
        1..=13 => format!("{}{}", LABELS[card.rank as usize - 1], symbol(card.suit)),
        _ => format!("{card:?}"),
    }
}

pub fn describe_cards(cards: &[Card]) -> String {
    if cards.is_empty() {
        return "no cards".to_string();
    }
    cards.iter().map(describe_card).collect::<Vec<_>>().join(" ")
}

/// Cards in deck order: by suit as in SUITS, then by rank.
pub fn sort_cards(cards: &[Card]) -> Vec<Card> {
    let mut sorted = cards.to_vec();
    sorted.sort_by_key(|card| (card.suit, card.rank));
    sorted
}
