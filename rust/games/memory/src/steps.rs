//! The steps of Memory, in order, with the checks that tell when each one works.

use kit::checks::{Check, Step, check};

use crate::Rules;
use crate::drawing::{cards_from, describe_cards};
use crate::model::{Card, Move, Status};

const NONE: &str = "0 down, 1 down, 0 down, 1 down";
const ONE_UP: &str = "0 up, 1 down, 0 down, 1 down";
const PAIR_UP: &str = "0 up, 1 down, 0 up, 1 down";
const TWO_DIFFERENT_UP: &str = "0 up, 1 up, 0 down, 1 down";
const FOUND_AND_ONE_UP: &str = "0 found, 1 up, 0 found, 1 down";
const LAST_PAIR_UP: &str = "0 found, 1 up, 0 found, 1 up";
const ALL_FOUND: &str = "0 found, 1 found, 0 found, 1 found";
const LATER_TURN: &str = "2 down, 0 found, 1 up, 0 found, 2 up, 1 down";

const TABLE: &str = " 0   1   2   3
 4   5   6   7
 8   9  10  11
12  13  14  15";

/// A check that shows the cards it's about.
fn on_table(check: Check, cards: &str) -> Check {
    check.with_context("cards", describe_cards(&cards_from(cards)))
}

/// Spells a card the way a learner would write it.
fn spell(card: Card) -> String {
    format!("Card {{ picture: {}, status: Status::{:?} }}", card.picture, card.status)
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

fn can_flip(rules: Rules) -> Vec<Check> {
    let flip = move |cards: &'static str, index: usize, where_: &str, expected: bool| {
        on_table(check(format!("can_flip(&cards, {index}), where {where_}"), move || (rules.can_flip)(&cards_from(cards), index), expected.to_string()), cards)
    };
    vec![
        flip(NONE, 0, "all cards are down", true),
        flip(ONE_UP, 0, "card 0 is already up", false),
        flip(TWO_DIFFERENT_UP, 2, "two cards are up", false),
        flip(FOUND_AND_ONE_UP, 3, "a pair is found and one card is up", true),
        flip(FOUND_AND_ONE_UP, 0, "card 0 is found", false),
    ]
}

fn make_pairs(rules: Rules) -> Vec<Check> {
    [(1, "[0, 0]"), (3, "[0, 0, 1, 1, 2, 2]"), (0, "[]"), (8, "[0, 0, 1, 1, 2, 2, 3, 3, 4, 4, 5, 5, 6, 6, 7, 7]")]
        .into_iter()
        .map(|(count, expected)| check(format!("make_pairs({count})"), move || (rules.make_pairs)(count), expected))
        .collect()
}

fn is_match(rules: Rules) -> Vec<Check> {
    let card = |picture| Card { picture, status: Status::Up };
    [(card(3), card(3), true), (card(3), card(5), false), (card(0), card(0), true)]
        .into_iter()
        .map(|(first, second, expected)| {
            check(format!("is_match({}, {})", spell(first), spell(second)), move || (rules.is_match)(first, second), expected.to_string())
        })
        .collect()
}

fn end_turn(rules: Rules) -> Vec<Check> {
    let end = move |cards: &'static str, where_: &str, expected: &str| {
        on_table(
            Check::new(
                format!("end_turn(cards), where {where_}"),
                move || (rules.end_turn)(cards_from(cards)),
                describe_cards(&cards_from(expected)),
                |cards: &Vec<Card>| describe_cards(cards),
            ),
            cards,
        )
    };
    vec![
        end(PAIR_UP, "the two cards that are up are a pair", "0 found, 1 down, 0 found, 1 down"),
        end(TWO_DIFFERENT_UP, "the two cards that are up are not a pair", NONE),
        end(LATER_TURN, "a pair is found already", "2 down, 0 found, 1 down, 0 found, 2 down, 1 down"),
        end(LAST_PAIR_UP, "the last pair is up", ALL_FOUND),
    ]
}

fn shuffle(rules: Rules) -> Vec<Check> {
    vec![
        check("shuffle(&[1, 2, 3, 4], &mut || 0.0)", move || (rules.shuffle)(&[1, 2, 3, 4], &mut || 0.0), "[2, 3, 4, 1]"),
        check("shuffle(&[1, 2, 3, 4], &mut || 0.5)", move || (rules.shuffle)(&[1, 2, 3, 4], &mut || 0.5), "[1, 4, 2, 3]"),
        check(
            "shuffle(&[1, 2, 3, 4, 5, 6], &mut random), where random() gives 0.9, then 0.1, 0.6, 0.3 and 0.7",
            move || (rules.shuffle)(&[1, 2, 3, 4, 5, 6], &mut sequence(&[0.9, 0.1, 0.6, 0.3, 0.7])),
            "[4, 2, 5, 3, 1, 6]",
        ),
    ]
}

fn pairs_found(rules: Rules) -> Vec<Check> {
    [
        (NONE, "all cards are down", 0),
        (FOUND_AND_ONE_UP, "a pair is found and one card is up", 1),
        (LAST_PAIR_UP, "a pair is found and the last pair is up", 1),
        (ALL_FOUND, "all cards are found", 2),
    ]
    .into_iter()
    .map(|(cards, where_, expected)| {
        on_table(check(format!("pairs_found(&cards), where {where_}"), move || (rules.pairs_found)(&cards_from(cards)), expected.to_string()), cards)
    })
    .collect()
}

fn turns_taken(rules: Rules) -> Vec<Check> {
    [(0, 0), (2, 1), (7, 3), (36, 18)]
        .into_iter()
        .map(|(flips, turns)| check(format!("turns_taken({flips})"), move || (rules.turns_taken)(flips), turns.to_string()))
        .collect()
}

fn is_won(rules: Rules) -> Vec<Check> {
    [
        (ALL_FOUND, "all cards are found", true),
        (FOUND_AND_ONE_UP, "a card is still down", false),
        (LAST_PAIR_UP, "the last pair is up, but not found yet", false),
    ]
    .into_iter()
    .map(|(cards, where_, expected)| {
        on_table(check(format!("is_won(&cards), where {where_}"), move || (rules.is_won)(&cards_from(cards)), expected.to_string()), cards)
    })
    .collect()
}

fn best_after(rules: Rules) -> Vec<Check> {
    [(None, 20, 20), (Some(15), 20, 15), (Some(15), 12, 12), (Some(15), 15, 15)]
        .into_iter()
        .map(|(best, turns, expected)| check(format!("best_after({best:?}, {turns})"), move || (rules.best_after)(best, turns), format!("{:?}", Some(expected))))
        .collect()
}

fn move_cursor(rules: Rules) -> Vec<Check> {
    let step = |col, row| Move { col, row };
    [(5, step(1, 0), 6), (5, step(0, 1), 9), (5, step(-1, 0), 4), (3, step(1, 0), 3), (12, step(0, 1), 12)]
        .into_iter()
        .map(|(index, direction, expected)| {
            check(format!("move_cursor({index}, {direction:?}, 4)"), move || (rules.move_cursor)(index, direction, 4), expected.to_string())
                .with_context("the cards on a table of 4 × 4", TABLE)
        })
        .collect()
}

pub fn steps() -> Vec<Step<Rules>> {
    vec![
        Step {
            name: "can_flip",
            file: "step01_can_flip.rs",
            goal: "Let a card be turned over when it is face down and fewer than two cards are up.",
            hint: "cards[index].status is the status of the clicked card; compare it with == Status::Down. To count the cards that are up, go over them with a for loop and a counter, or use cards.iter().filter(|card| card.status == Status::Up).count(). Put the two conditions together with &&.",
            try_it: "Click a card, then another: they turn over, wait a moment and turn back. Every card shows the same picture. You'll fix that next.",
            checks: can_flip,
        },
        Step {
            name: "make_pairs",
            file: "step02_make_pairs.rs",
            goal: "Make a Vec with every picture in it twice.",
            hint: "Loop over the pictures instead of the cards, with for picture in 0..pair_count, and push each one twice. Or keep the loop over the cards and work out the picture of each with card / 2.",
            try_it: "Turn over some cards: every picture is there twice, and the two cards of a pair lie side by side.",
            checks: make_pairs,
        },
        Step {
            name: "is_match",
            file: "step03_is_match.rs",
            goal: "Find out whether two cards are a pair.",
            hint: "first.picture is the picture of the first card. Compare it with == and return the result.",
            try_it: "Turn over the two cards of a pair: they rise a little, and the line under the board says it's a pair. Then they still turn back. You'll fix that next.",
            checks: is_match,
        },
        Step {
            name: "end_turn",
            file: "step04_end_turn.rs",
            goal: "Keep a pair face up as Found, and turn two different cards face down.",
            hint: "After the filter, face_up[0] and face_up[1] are the two cards to give to is_match. In Rust, if gives a value, so let status = if condition { Status::Found } else { Status::Down }; picks one of the two.",
            try_it: "Find a pair: now it stays face up. Find them all! It's easy while they lie side by side.",
            checks: end_turn,
        },
        Step {
            name: "shuffle",
            file: "step05_shuffle.rs",
            goal: "Mix up a list of numbers.",
            hint: "for i in (1..result.len()).rev() counts down from the last position to 1. result.swap(i, j) swaps the numbers at i and j.",
            try_it: "The pairs are mixed up: now you need a good memory! Press New game for another deal.",
            checks: shuffle,
        },
        Step {
            name: "pairs_found",
            file: "step06_pairs_found.rs",
            goal: "Count the pairs that have been found.",
            hint: "cards.iter().filter(|card| ...).count() counts the cards for which your test is true. Test for card.status == Status::Found, then divide by 2.",
            try_it: "The Pairs number at the top counts up each time you find a pair.",
            checks: pairs_found,
        },
        Step {
            name: "turns_taken",
            file: "step07_turns_taken.rs",
            goal: "Work out how many turns two flips at a time make.",
            hint: "Divide by 2. When Rust divides whole numbers, it drops what is left over, so 7 / 2 is 3: half a turn doesn't count.",
            try_it: "The Turns number counts your turns: it goes up each time you turn over the second card.",
            checks: turns_taken,
        },
        Step {
            name: "is_won",
            file: "step08_is_won.rs",
            goal: "Find out whether every pair has been found.",
            hint: "cards.iter().all(|card| ...) is true when your test is true for every card. Or compare your pairs_found(cards) with the number of pairs: cards.len() / 2.",
            try_it: "Find every pair: the game is over and tells you how many turns you took. Try to beat that!",
            checks: is_won,
        },
        Step {
            name: "best_after",
            file: "step09_best_after.rs",
            goal: "Keep the fewest turns as the best score.",
            hint: "match best { None => ..., Some(best) => ... } handles both cases. best.min(turns) gives the smaller of two numbers. Return it inside Some(...), because the function returns an Option.",
            try_it: "Win a game: Best shows your turns, and the game remembers them, even after you close it. Each size has its own best.",
            checks: best_after,
        },
        Step {
            name: "move_cursor",
            file: "step10_move_cursor.rs",
            goal: "Move the keyboard cursor one card, but never off the table.",
            hint: "% gives what is left over after a division: 6 % 4 is 2, so card 6 is in column 2, and 6 / 4 is 1, so it is in row 1. A usize can't go below 0, so turn index and size into i32 with as i32 before you add. Check the four edges with ||, and turn the answer back with as usize.",
            try_it: "Press an arrow key: a white frame shows which card you're on. Move it with the arrow keys and turn cards over with Enter. No mouse needed.",
            checks: move_cursor,
        },
    ]
}
