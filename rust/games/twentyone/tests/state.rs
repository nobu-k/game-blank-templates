use std::collections::HashSet;

use kit::Random;
use twentyone::cards::{cards_from, describe_cards, sort_cards};
use twentyone::model::{BETS, GameState, MIN_BET, Outcome, Phase, START_CHIPS};
use twentyone::{SOLUTION as RULES, game, state};

fn fresh() -> GameState {
    state::first_game(&RULES, START_CHIPS)
}

#[test]
fn a_new_deck_has_every_card_once() {
    let deck = game::new_deck();
    assert_eq!(deck.iter().collect::<HashSet<_>>().len(), 52);
    let mut random = Random::seeded(1);
    let shuffled = game::shuffle(&deck, &mut || random.next_f64());
    assert_ne!(shuffled, deck);
    assert_eq!(sort_cards(&shuffled), sort_cards(&deck));
}

#[test]
fn cards_read_and_write_as_text() {
    let cards = cards_from("A♠ 10♥ Q♦ 7♣");
    assert_eq!(cards[1].rank, 10);
    assert_eq!(describe_cards(&cards), "A♠ 10♥ Q♦ 7♣");
    assert_eq!(describe_cards(&[]), "no cards");
}

#[test]
fn the_deal_goes_you_dealer_you_dealer() {
    let state = state::deal_from(&RULES, &fresh(), &cards_from("9♠ 10♥ 7♦ 6♣ 2♠ 3♠"));
    assert_eq!(describe_cards(&state.player), "9♠ 7♦");
    assert_eq!(describe_cards(&state.dealer), "10♥ 6♣");
    assert_eq!(describe_cards(&state.deck), "2♠ 3♠");
    assert_eq!((state.phase, state.round), (Phase::Player, 1));
    assert_eq!(describe_cards(state::visible_dealer_cards(&state)), "10♥");
}

#[test]
fn a_natural_ends_the_round_at_once_and_pays_3_to_2() {
    let state = state::deal_from(&RULES, &fresh(), &cards_from("A♠ 9♥ K♦ 7♣"));
    assert_eq!((state.phase, state.result), (Phase::Ready, Some(Outcome::Natural)));
    assert_eq!((state.won, state.chips, state.best), (15, 115, 115));
}

#[test]
fn going_bust_loses_the_bet() {
    let state = state::deal_from(&RULES, &fresh(), &cards_from("10♠ 9♥ 6♦ 7♣ K♠"));
    let state = state::hit(&RULES, &state);
    assert_eq!((state.result, state.chips), (Some(Outcome::Lose), 90));
    assert_eq!(state::hit(&RULES, &state), state);
}

#[test]
fn the_dealer_draws_one_card_at_a_time_until_17() {
    let state = state::deal_from(&RULES, &fresh(), &cards_from("10♠ 5♥ 9♦ 6♣ 2♠ 4♦ 10♣"));
    let state = state::stand(&RULES, &state);
    assert_eq!((state.phase, state.dealer.len()), (Phase::Dealer, 2));
    let state = state::dealer_draws(&RULES, &state);
    assert_eq!((state.phase, state.dealer.len()), (Phase::Dealer, 3));
    let state = state::dealer_draws(&RULES, &state);
    assert_eq!(describe_cards(&state.dealer), "5♥ 6♣ 2♠ 4♦");
    assert_eq!((state.phase, state.result, state.chips), (Phase::Ready, Some(Outcome::Win), 110));
}

#[test]
fn the_bet_follows_what_you_can_pay() {
    assert_eq!(state::affordable_bet(25, 17), 15);
    assert_eq!(state::affordable_bet(10, 3), MIN_BET);
    let state = state::pick_bet(&fresh(), 25);
    assert_eq!((state.bet, state.picked_bet), (25, 25));
    assert_eq!(state::pick_bet(&state, 7), state);
}

#[test]
fn read_best() {
    assert_eq!(state::read_best(None), START_CHIPS);
    assert_eq!(state::read_best(Some(250)), 250);
    assert_eq!(state::read_best(Some(3)), START_CHIPS);
}

#[test]
fn a_whole_game_until_out_of_chips() {
    let mut random = Random::seeded(5);
    let mut state = state::pick_bet(&fresh(), BETS[BETS.len() - 1]);
    let mut rounds = 0;
    while !state::is_over(&state) && rounds < 500 {
        state = state::deal(&RULES, &state, &mut || random.next_f64());
        while state.phase == Phase::Player {
            state = state::hit(&RULES, &state);
        }
        while state.phase == Phase::Dealer {
            state = state::dealer_draws(&RULES, &state);
        }
        rounds += 1;
        assert!(state.chips <= state.peak);
    }
    assert!(state::is_over(&state));
    assert_eq!(state::deal(&RULES, &state, &mut || random.next_f64()), state);
    let after = state::new_game(&RULES, &state);
    assert_eq!((after.chips, after.round, after.picked_bet), (START_CHIPS, state.round + 1, BETS[BETS.len() - 1]));
}
