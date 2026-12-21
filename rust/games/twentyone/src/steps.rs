//! The steps of Twenty-One, in order, with the checks that tell when each one works.

use std::collections::HashSet;

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::cards::{cards_from, describe_cards, sort_cards};
use crate::model::{Card, Outcome, Suit};

/// Spells a card the way a learner would write it.
fn spell(card: Card) -> String {
    format!("Card {{ rank: {}, suit: Suit::{:?} }}", card.rank, card.suit)
}

/// Gives the numbers in values one after the other, for a random() that can be checked.
fn sequence(values: &'static [f64]) -> impl FnMut() -> f64 {
    let mut next = 0;
    move || {
        let value = values[next % values.len()];
        next += 1;
        value
    }
}

/// The cards of a Vec in deck order, as text: their order doesn't matter.
fn describe_sorted(cards: &[Card]) -> String {
    describe_cards(&sort_cards(cards))
}

/// A check about one hand, named in the call. Each call gets its own cards.
fn hand_check<T: std::fmt::Debug + 'static>(name: &str, hand: &'static str, run: fn(&[Card]) -> T, expected: T) -> Check {
    check(format!("{name}(&cards) with {hand}"), move || run(&cards_from(hand)), format!("{expected:?}"))
}

fn new_deck(rules: Rules) -> Vec<Check> {
    let picked = move |test: fn(&Card) -> bool| move || (rules.new_deck)().into_iter().filter(test).collect::<Vec<Card>>();
    vec![
        check("new_deck().len()", move || (rules.new_deck)().len(), "52"),
        Check::new(
            "the hearts in new_deck(), by rank",
            picked(|card| card.suit == Suit::Hearts),
            "A♥ 2♥ 3♥ 4♥ 5♥ 6♥ 7♥ 8♥ 9♥ 10♥ J♥ Q♥ K♥",
            |cards: &Vec<Card>| describe_sorted(cards),
        ),
        Check::new("the queens in new_deck()", picked(|card| card.rank == 12), "Q♠ Q♥ Q♦ Q♣", |cards: &Vec<Card>| describe_sorted(cards)),
        check("how many different cards new_deck() has", move || (rules.new_deck)().into_iter().collect::<HashSet<Card>>().len(), "52"),
    ]
}

fn card_label(rules: Rules) -> Vec<Check> {
    let card = |rank, suit| Card { rank, suit };
    [
        (card(1, Suit::Spades), "A"),
        (card(10, Suit::Diamonds), "10"),
        (card(11, Suit::Clubs), "J"),
        (card(12, Suit::Hearts), "Q"),
        (card(13, Suit::Spades), "K"),
    ]
    .into_iter()
    .map(|(card, label)| check(format!("card_label({})", spell(card)), move || (rules.card_label)(card), format!("{label:?}")))
    .collect()
}

fn shuffle(rules: Rules) -> Vec<Check> {
    const FOUR: &str = "A♠ 2♠ 3♠ 4♠";
    const SIX: &str = "A♠ 2♠ 3♠ 4♠ 5♠ 6♠";
    let describe = |cards: &Vec<Card>| describe_cards(cards);
    vec![
        Check::new("shuffle(&cards, &mut || 0.0)", move || (rules.shuffle)(&cards_from(FOUR), &mut || 0.0), "2♠ 3♠ 4♠ A♠", describe).with_context("cards", FOUR),
        Check::new("shuffle(&cards, &mut || 0.5)", move || (rules.shuffle)(&cards_from(FOUR), &mut || 0.5), "A♠ 4♠ 2♠ 3♠", describe).with_context("cards", FOUR),
        Check::new(
            "shuffle(&cards, &mut random), where random() gives 0.9, then 0.1, 0.6, 0.3 and 0.7",
            move || (rules.shuffle)(&cards_from(SIX), &mut sequence(&[0.9, 0.1, 0.6, 0.3, 0.7])),
            "4♠ 2♠ 5♠ 3♠ A♠ 6♠",
            describe,
        )
        .with_context("cards", SIX),
    ]
}

fn card_value(rules: Rules) -> Vec<Check> {
    let card = |rank, suit| Card { rank, suit };
    [(card(1, Suit::Clubs), 1), (card(7, Suit::Hearts), 7), (card(10, Suit::Diamonds), 10), (card(11, Suit::Spades), 10), (card(13, Suit::Hearts), 10)]
        .into_iter()
        .map(|(card, value)| check(format!("card_value({})", spell(card)), move || (rules.card_value)(card), value.to_string()))
        .collect()
}

fn hand_value(rules: Rules) -> Vec<Check> {
    [("K♠ 7♥", 17), ("A♠ 6♥", 17), ("A♠ 6♥ 9♦", 16), ("A♠ A♥ 9♦", 21), ("A♠ A♥ A♦ A♣", 14)]
        .into_iter()
        .map(|(hand, total)| hand_check("hand_value", hand, rules.hand_value, total))
        .collect()
}

fn is_bust(rules: Rules) -> Vec<Check> {
    [("K♠ Q♥ 2♦", true), ("K♠ Q♥ A♦", false), ("10♣ 9♦", false), ("A♠ A♥ K♦ Q♣", true)]
        .into_iter()
        .map(|(hand, bust)| hand_check("is_bust", hand, rules.is_bust, bust))
        .collect()
}

fn is_natural(rules: Rules) -> Vec<Check> {
    [("A♠ K♥", true), ("Q♦ A♣", true), ("7♠ 7♥ 7♦", false), ("K♠ Q♥", false)]
        .into_iter()
        .map(|(hand, natural)| hand_check("is_natural", hand, rules.is_natural, natural))
        .collect()
}

fn dealer_should_hit(rules: Rules) -> Vec<Check> {
    [("10♠ 6♥", true), ("10♠ 7♥", false), ("A♠ 6♥", false), ("5♣ 2♦", true)]
        .into_iter()
        .map(|(hand, draws)| hand_check("dealer_should_hit", hand, rules.dealer_should_hit, draws))
        .collect()
}

/// An outcome as a learner writes it: Outcome::Win.
fn spell_outcome(result: &Outcome) -> String {
    format!("Outcome::{result:?}")
}

fn outcome(rules: Rules) -> Vec<Check> {
    [
        ("K♠ 7♥", "10♣ 9♦", Outcome::Lose),
        ("10♠ 8♥", "K♣ 6♦ 9♥", Outcome::Win),
        ("K♠ Q♥ 5♦", "10♣ 6♦ 9♥", Outcome::Lose),
        ("A♠ K♥", "10♣ 7♦", Outcome::Natural),
        ("A♠ K♥", "A♦ Q♣", Outcome::Push),
    ]
    .into_iter()
    .map(|(player, dealer, result)| {
        Check::new(
            format!("outcome(&player, &dealer) with you {player}, dealer {dealer}"),
            move || (rules.outcome)(&cards_from(player), &cards_from(dealer)),
            spell_outcome(&result),
            spell_outcome,
        )
    })
    .collect()
}

fn payout(rules: Rules) -> Vec<Check> {
    [(10, Outcome::Win, 10), (10, Outcome::Lose, -10), (10, Outcome::Push, 0), (10, Outcome::Natural, 15), (5, Outcome::Natural, 7)]
        .into_iter()
        .map(|(bet, result, chips)| check(format!("payout({bet}, {})", spell_outcome(&result)), move || (rules.payout)(bet, result), chips.to_string()))
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "new_deck",
            file: "step01_new_deck.rs",
            goal: "Put all 52 cards in the deck.",
            hint: "Inside the loop over the suits, write a second loop: for rank in 1..=13 { ... }, and push Card { rank, suit } in it. 1..=13 goes up to and including 13; 1..13 would stop just before it.",
            try_it: "Press Deal, then Hit a few times: the cards come from a full deck now, always in the same order. The aces say 1: you'll fix that next.",
            checks: new_deck,
        },
        Step {
            name: "card_label",
            file: "step02_card_label.rs",
            goal: "Show A, J, Q and K on the cards.",
            hint: "match card.rank { 1 => \"A\".to_string(), ... } picks a label for each rank. Add arms for 11, 12 and 13, and end with rank => rank.to_string() for every other rank.",
            try_it: "Deal: the ace says A now. Hit until you get a jack, a queen and a king. Every round deals the same cards: you'll shuffle them next.",
            checks: card_label,
        },
        Step {
            name: "shuffle",
            file: "step03_shuffle.rs",
            goal: "Mix up the deck before each round.",
            hint: "for i in (1..result.len()).rev() counts down from the last position to 1. result.swap(i, j) swaps the cards at i and j.",
            try_it: "Deal a few rounds: the cards are different every time. Look at the totals beside the hands: a king counts 13! You'll fix that next.",
            checks: shuffle,
        },
        Step {
            name: "card_value",
            file: "step04_card_value.rs",
            goal: "Count a jack, a queen or a king as 10.",
            hint: "card.rank.min(10) is the smaller of the rank and 10: the rank, but never more than 10. An if works too.",
            try_it: "Deal a few rounds and look at the totals: J, Q and K count 10 now. An ace still counts 1: you'll fix that next.",
            checks: card_value,
        },
        Step {
            name: "hand_value",
            file: "step05_hand_value.rs",
            goal: "Let one ace count 11 when that doesn't take the hand over 21.",
            hint: "cards.iter().any(|card| card.rank == 1) is true if any of the cards is an ace. Or set a variable to true inside the loop when you come across one.",
            try_it: "Deal until you get an ace: with a 7 it makes 18. Hit, and when 11 would take you over 21, the ace counts 1 again.",
            checks: hand_value,
        },
        Step {
            name: "is_bust",
            file: "step06_is_bust.rs",
            goal: "Find out whether a hand is over 21.",
            hint: "A comparison such as a > b is already true or false, so you can return it as it is, without an if.",
            try_it: "Hit until you go over 21: your hand says Bust, and the round ends at once. Every round still ends in a push: who wins comes in step 9.",
            checks: is_bust,
        },
        Step {
            name: "is_natural",
            file: "step07_is_natural.rs",
            goal: "Spot twenty-one in the first two cards.",
            hint: "cards.len() is the number of cards. Put the two conditions together with &&, which is true only when both are.",
            try_it: "Deal until you or the dealer get an ace with a 10, J, Q or K: the round ends at once, and the hand says Twenty-one. It can take a few rounds!",
            checks: is_natural,
        },
        Step {
            name: "dealer_should_hit",
            file: "step08_dealer_should_hit.rs",
            goal: "Make the dealer draw while under 17.",
            hint: "One comparison with hand_value(cards) is enough. Is 17 itself under 17?",
            try_it: "Stand: the dealer turns over the hidden card, then draws one card at a time until reaching 17 or more. Sometimes that's one card too many!",
            checks: dealer_should_hit,
        },
        Step {
            name: "outcome",
            file: "step09_outcome.rs",
            goal: "Decide who won the round.",
            hint: "Write the checks as ifs, one after the other, each with its own return. For the last one, put hand_value(player) and hand_value(dealer) in two variables and compare those.",
            try_it: "Play a few rounds: the table says who won each one. Your chips don't change yet: that's the last step.",
            checks: outcome,
        },
        Step {
            name: "payout",
            file: "step10_payout.rs",
            goal: "Win and lose chips.",
            hint: "match result { Outcome::Win => bet, ... } gives one value for each result. For a natural, multiply first: bet * 3 / 2. The other way round, 5 / 2 is already 2.",
            try_it: "Your chips go up and down now, and a natural pays 3 to 2. Run out of chips and the game is over. Best remembers the most chips you ever had.",
            checks: payout,
        },
    ]
}
