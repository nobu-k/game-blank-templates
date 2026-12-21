from games.memory import game
from games.memory import state as play
from games.memory.drawing import cards_from, describe_cards
from games.memory.model import Card

NO_BEST = {4: None, 6: None}


def run(state, *actions):
    """Plays the actions one after the other: a card's index to flip it, or 'end' to end the turn."""
    for action in actions:
        state = play.end_turn(game, state) if action == "end" else play.flip(game, state, action)
    return state


def test_deal_lays_out_every_picture_twice_face_down():
    for size in (4, 6):
        cards = play.deal(game, size)
        assert len(cards) == size * size
        assert sorted(card.picture for card in cards) == game.make_pairs(size * size // 2)
        assert all(card.status == "down" for card in cards)


def test_deal_shuffles_the_pairs():
    cards = play.deal(game, 4, lambda: 0)
    assert [card.picture for card in cards] != game.make_pairs(8)


START = play.start_game(4, cards_from("0 down, 1 down, 1 down, 0 down"), NO_BEST)


def test_turns_over_two_cards_and_no_more():
    state = run(START, 0, 0, 1, 2)
    assert describe_cards(state.cards) == describe_cards(cards_from("0 up, 1 up, 1 down, 0 down"))
    assert state.flips == 2


def test_keeps_a_pair_and_turns_other_cards_back():
    missed = run(START, 0, 1, "end")
    assert play.face_up_cards(missed.cards) == []
    assert all(card.status == "down" for card in missed.cards)
    found = run(missed, 1, 2, "end")
    assert [card.status for card in found.cards] == ["down", "found", "found", "down"]


def test_ignores_the_end_of_a_turn_while_fewer_than_two_cards_are_up():
    one = run(START, 0)
    assert play.end_turn(game, one) is one


def test_records_the_best_score_when_the_last_pair_is_found():
    won = run(START, 0, 1, "end", 0, 3, "end", 1, 2, "end")
    assert all(card.status == "found" for card in won.cards)
    assert won.flips == 6
    assert won.best == {4: 3, 6: None}
    assert won.is_record

    again = run(play.start_game(4, START.cards, won.best), 0, 1, "end", 0, 2, "end", 0, 3, "end", 1, 2, "end")
    assert again.best == {4: 3, 6: None}
    assert not again.is_record

    better = run(play.start_game(4, START.cards, won.best), 0, 3, "end", 1, 2, "end")
    assert better.best == {4: 2, 6: None}
    assert better.is_record


def test_plays_a_whole_shuffled_game_through():
    state = play.start_game(6, play.deal(game, 6), NO_BEST)

    def places_of(picture):
        return [index for index, card in enumerate(state.cards) if card.picture == picture]

    # One miss, then every pair in turn.
    miss = next(index for index, card in enumerate(state.cards) if card.picture != state.cards[0].picture)
    state = run(state, 0, miss, "end")
    for picture in range(18):
        first, second = places_of(picture)
        state = run(state, first, second, "end")
    assert all(card.status == "found" for card in state.cards)
    assert state.flips == 38
    assert state.best == {4: None, 6: 19}
    assert state.is_record


def test_starts_a_new_game_without_losing_best_scores():
    old = play.start_game(4, START.cards, {4: 12, 6: None})
    following = play.new_game(game, run(old, 0, 1), 6)
    assert following.size == 6
    assert following.flips == 0
    assert following.best == {4: 12, 6: None}
    assert len(following.cards) == 36


def test_read_best_keeps_sensible_stored_scores_and_drops_the_rest():
    assert play.read_best({"4": 14, "6": "x"}) == {4: 14, 6: None}
    assert play.read_best({"4": -1, "6": 2.5}) == NO_BEST
    assert play.read_best({"4": True}) == NO_BEST
    assert play.read_best(None) == NO_BEST
    assert play.read_best([3]) == NO_BEST


def test_describe_cards_lines_up_a_table():
    assert describe_cards(cards_from("0 up, 1 found")) == "index   0     1\npicture 0     1\nstatus  up    found"
    assert describe_cards([]) == "no cards"
    assert Card(3, "up") == Card(3, "up")
