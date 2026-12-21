import random

from games.twentyone import game
from games.twentyone import state as play
from games.twentyone.cards import cards_from, describe_cards
from games.twentyone.model import BETS, MIN_BET, START_CHIPS


def fresh():
    return play.start_game(game, START_CHIPS)


def test_a_new_deck_has_every_card_once():
    deck = game.new_deck()
    assert len(set(deck)) == 52
    assert sorted(game.shuffle(deck, random.Random(1).random), key=repr) == sorted(deck, key=repr)


def test_the_deal_goes_you_dealer_you_dealer():
    state = play.deal_from(game, fresh(), cards_from("9♠ 10♥ 7♦ 6♣ 2♠ 3♠"))
    assert describe_cards(state.player) == "9♠ 7♦"
    assert describe_cards(state.dealer) == "10♥ 6♣"
    assert describe_cards(state.deck) == "2♠ 3♠"
    assert state.phase == "player" and state.round == 1
    assert describe_cards(play.visible_dealer_cards(state)) == "10♥"


def test_a_natural_ends_the_round_at_once_and_pays_3_to_2():
    state = play.deal_from(game, fresh(), cards_from("A♠ 9♥ K♦ 7♣"))
    assert state.phase == "ready" and state.result == "natural"
    assert state.won == 15 and state.chips == 115 and state.best == 115


def test_going_bust_loses_the_bet():
    state = play.deal_from(game, fresh(), cards_from("10♠ 9♥ 6♦ 7♣ K♠"))
    state = play.hit(game, state)
    assert state.result == "lose" and state.chips == 90
    assert play.hit(game, state) == state


def test_the_dealer_draws_one_card_at_a_time_until_17():
    state = play.deal_from(game, fresh(), cards_from("10♠ 5♥ 9♦ 6♣ 2♠ 4♦ 10♣"))
    state = play.stand(game, state)
    assert state.phase == "dealer" and len(state.dealer) == 2
    state = play.dealer_draws(game, state)
    assert len(state.dealer) == 3 and state.phase == "dealer"
    state = play.dealer_draws(game, state)
    assert describe_cards(state.dealer) == "5♥ 6♣ 2♠ 4♦"
    assert state.phase == "ready" and state.result == "win" and state.chips == 110


def test_the_bet_follows_what_you_can_pay():
    assert play.affordable_bet(25, 17) == 15
    assert play.affordable_bet(10, 3) == MIN_BET
    state = play.pick_bet(fresh(), 25)
    assert state.bet == 25 and state.picked_bet == 25
    assert play.pick_bet(state, 7) == state


def test_read_best():
    assert play.read_best(None) == START_CHIPS
    assert play.read_best(250.7) == 250
    assert play.read_best(3) == START_CHIPS
    assert play.read_best("lots") == START_CHIPS


def test_a_whole_game_until_out_of_chips():
    rng = random.Random(5)
    state = play.pick_bet(fresh(), BETS[-1])
    rounds = 0
    while not play.is_over(state) and rounds < 500:
        state = play.deal(game, state, rng.random)
        while state.phase == "player":
            state = play.hit(game, state)
        while state.phase == "dealer":
            state = play.dealer_draws(game, state)
        rounds += 1
        assert state.chips == state.peak or state.chips < state.peak
    assert play.is_over(state)
    assert play.deal(game, state, rng.random) == state
    after = play.new_game(game, state)
    assert after.chips == START_CHIPS and after.round == state.round + 1 and after.picked_bet == BETS[-1]
