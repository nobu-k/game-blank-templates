use std::collections::BTreeMap;

use kit::Random;
use memory::drawing::{cards_from, describe_cards};
use memory::model::{GameState, Status};
use memory::{SOLUTION as RULES, game, state};

/// Plays the actions one after the other: Some(index) to flip a card, None to end the turn.
fn play(mut current: GameState, actions: &[Option<usize>]) -> GameState {
    for action in actions {
        current = match action {
            Some(index) => state::flip(&RULES, &current, *index),
            None => state::end_turn(&RULES, &current),
        };
    }
    current
}

const END: Option<usize> = None;

fn start() -> GameState {
    state::start_game(4, cards_from("0 down, 1 down, 1 down, 0 down"), BTreeMap::new())
}

#[test]
fn deal_lays_out_every_picture_twice_face_down() {
    for size in [4, 6] {
        let cards = state::deal(&RULES, size, &mut Random::seeded(3));
        assert_eq!(cards.len(), size * size);
        let mut pictures: Vec<usize> = cards.iter().map(|card| card.picture).collect();
        pictures.sort();
        assert_eq!(pictures, game::make_pairs(size * size / 2));
        assert!(cards.iter().all(|card| card.status == Status::Down));
    }
}

#[test]
fn deal_shuffles_the_pairs() {
    let cards = state::deal(&RULES, 4, &mut Random::seeded(5));
    assert_ne!(cards.iter().map(|card| card.picture).collect::<Vec<_>>(), game::make_pairs(8));
}

#[test]
fn turns_over_two_cards_and_no_more() {
    let after = play(start(), &[Some(0), Some(0), Some(1), Some(2)]);
    assert_eq!(describe_cards(&after.cards), describe_cards(&cards_from("0 up, 1 up, 1 down, 0 down")));
    assert_eq!(after.flips, 2);
}

#[test]
fn keeps_a_pair_and_turns_other_cards_back() {
    let missed = play(start(), &[Some(0), Some(1), END]);
    assert!(state::face_up_cards(&missed.cards).is_empty());
    assert!(missed.cards.iter().all(|card| card.status == Status::Down));
    let found = play(missed, &[Some(1), Some(2), END]);
    let statuses: Vec<Status> = found.cards.iter().map(|card| card.status).collect();
    assert_eq!(statuses, [Status::Down, Status::Found, Status::Found, Status::Down]);
}

#[test]
fn ignores_the_end_of_a_turn_while_fewer_than_two_cards_are_up() {
    let one = play(start(), &[Some(0)]);
    assert_eq!(state::end_turn(&RULES, &one), one);
}

#[test]
fn records_the_best_score_when_the_last_pair_is_found() {
    let won = play(start(), &[Some(0), Some(1), END, Some(0), Some(3), END, Some(1), Some(2), END]);
    assert!(won.cards.iter().all(|card| card.status == Status::Found));
    assert_eq!(won.flips, 6);
    assert_eq!(won.best, BTreeMap::from([(4, 3)]));
    assert!(won.is_record);

    let again_start = state::start_game(4, start().cards, won.best.clone());
    let again = play(again_start.clone(), &[Some(0), Some(1), END, Some(0), Some(2), END, Some(0), Some(3), END, Some(1), Some(2), END]);
    assert_eq!(again.best, BTreeMap::from([(4, 3)]));
    assert!(!again.is_record);

    let better = play(again_start, &[Some(0), Some(3), END, Some(1), Some(2), END]);
    assert_eq!(better.best, BTreeMap::from([(4, 2)]));
    assert!(better.is_record);
}

#[test]
fn plays_a_whole_shuffled_game_through() {
    let mut current = state::start_game(6, state::deal(&RULES, 6, &mut Random::seeded(9)), BTreeMap::new());
    let first = current.cards[0].picture;
    let miss = current.cards.iter().position(|card| card.picture != first).unwrap();
    current = play(current, &[Some(0), Some(miss), END]);
    for picture in 0..18 {
        let places: Vec<usize> = (0..36).filter(|&index| current.cards[index].picture == picture).collect();
        current = play(current, &[Some(places[0]), Some(places[1]), END]);
    }
    assert!(current.cards.iter().all(|card| card.status == Status::Found));
    assert_eq!(current.flips, 38);
    assert_eq!(current.best, BTreeMap::from([(6, 19)]));
    assert!(current.is_record);
}

#[test]
fn starts_a_new_game_without_losing_best_scores() {
    let old = play(state::start_game(4, start().cards, BTreeMap::from([(4, 12)])), &[Some(0), Some(1)]);
    let next = state::new_game(&RULES, &old, 6, &mut Random::seeded(1));
    assert_eq!(next.size, 6);
    assert_eq!(next.flips, 0);
    assert_eq!(next.best, BTreeMap::from([(4, 12)]));
    assert_eq!(next.cards.len(), 36);
}

#[test]
fn describe_cards_lines_up_a_table() {
    assert_eq!(describe_cards(&cards_from("0 up, 1 found")), "index   0     1\npicture 0     1\nstatus  Up    Found");
    assert_eq!(describe_cards(&[]), "no cards");
}
