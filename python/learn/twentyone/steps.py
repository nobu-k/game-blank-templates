"""The steps of Twenty-One, in order, with the checks that tell when each one works."""

from __future__ import annotations

from games.shared.checks import Step, check
from games.twentyone.cards import cards_from, describe_cards, sort_cards
from games.twentyone.model import Card


def sequence(*values: float):
    """Gives the numbers in values one after the other, for a random() that can be checked."""
    position = 0

    def next_value() -> float:
        nonlocal position
        value = values[position % len(values)]
        position += 1
        return value

    return next_value


def describe_sorted(cards) -> str:
    """The cards of a list in deck order, as text: their order doesn't matter."""
    return describe_cards(sort_cards(cards)) if isinstance(cards, list) else repr(cards)


def hand_check(name: str, hand: str, run, expected) -> object:
    """A check about one hand, named in the call. Each call gets its own cards."""
    return check(f"{name}(cards) with {hand}", lambda: run(cards_from(hand)), repr(expected))


def new_deck_checks(rules):
    def picked(test):
        return lambda: [each for each in rules.new_deck() if test(each)]

    return [
        check("len(new_deck())", lambda: len(rules.new_deck()), "52"),
        check(
            "the hearts in new_deck(), by rank",
            picked(lambda each: getattr(each, "suit", None) == "hearts"),
            "A♥ 2♥ 3♥ 4♥ 5♥ 6♥ 7♥ 8♥ 9♥ 10♥ J♥ Q♥ K♥",
            describe_sorted,
        ),
        check("the queens in new_deck()", picked(lambda each: getattr(each, "rank", None) == 12), "Q♠ Q♥ Q♦ Q♣", describe_sorted),
        check(
            "how many different cards new_deck() has",
            lambda: len({(getattr(each, "rank", None), getattr(each, "suit", None)) for each in rules.new_deck()}),
            "52",
        ),
    ]


def card_label_checks(rules):
    cards = [(Card(1, "spades"), "A"), (Card(10, "diamonds"), "10"), (Card(11, "clubs"), "J"), (Card(12, "hearts"), "Q"), (Card(13, "spades"), "K")]
    return [check(f"card_label({card!r})", lambda card=card: rules.card_label(card), repr(label)) for card, label in cards]


def shuffle_checks(rules):
    four = "A♠ 2♠ 3♠ 4♠"
    six = "A♠ 2♠ 3♠ 4♠ 5♠ 6♠"

    def unchanged():
        cards = cards_from(four)
        rules.shuffle(cards, lambda: 0)
        return cards

    return [
        check("shuffle(cards, lambda: 0)", lambda: rules.shuffle(cards_from(four), lambda: 0), "2♠ 3♠ 4♠ A♠", describe_cards, [("cards", four)]),
        check("shuffle(cards, lambda: 0.5)", lambda: rules.shuffle(cards_from(four), lambda: 0.5), "A♠ 4♠ 2♠ 3♠", describe_cards, [("cards", four)]),
        check(
            "shuffle(cards, random), where random() gives 0.9, then 0.1, 0.6, 0.3 and 0.7",
            lambda: rules.shuffle(cards_from(six), sequence(0.9, 0.1, 0.6, 0.3, 0.7)),
            "4♠ 2♠ 5♠ 3♠ A♠ 6♠",
            describe_cards,
            [("cards", six)],
        ),
        check("cards after shuffle(cards, lambda: 0)", unchanged, four, describe_cards),
    ]


def card_value_checks(rules):
    cards = [(Card(1, "clubs"), 1), (Card(7, "hearts"), 7), (Card(10, "diamonds"), 10), (Card(11, "spades"), 10), (Card(13, "hearts"), 10)]
    return [check(f"card_value({card!r})", lambda card=card: rules.card_value(card), repr(value)) for card, value in cards]


def hand_value_checks(rules):
    hands = [("K♠ 7♥", 17), ("A♠ 6♥", 17), ("A♠ 6♥ 9♦", 16), ("A♠ A♥ 9♦", 21), ("A♠ A♥ A♦ A♣", 14)]
    return [hand_check("hand_value", hand, rules.hand_value, total) for hand, total in hands]


def is_bust_checks(rules):
    hands = [("K♠ Q♥ 2♦", True), ("K♠ Q♥ A♦", False), ("10♣ 9♦", False), ("A♠ A♥ K♦ Q♣", True)]
    return [hand_check("is_bust", hand, rules.is_bust, bust) for hand, bust in hands]


def is_natural_checks(rules):
    hands = [("A♠ K♥", True), ("Q♦ A♣", True), ("7♠ 7♥ 7♦", False), ("K♠ Q♥", False)]
    return [hand_check("is_natural", hand, rules.is_natural, natural) for hand, natural in hands]


def dealer_should_hit_checks(rules):
    hands = [("10♠ 6♥", True), ("10♠ 7♥", False), ("A♠ 6♥", False), ("5♣ 2♦", True)]
    return [hand_check("dealer_should_hit", hand, rules.dealer_should_hit, draws) for hand, draws in hands]


def outcome_checks(rules):
    rounds = [
        ("K♠ 7♥", "10♣ 9♦", "lose"),
        ("10♠ 8♥", "K♣ 6♦ 9♥", "win"),
        ("K♠ Q♥ 5♦", "10♣ 6♦ 9♥", "lose"),
        ("A♠ K♥", "10♣ 7♦", "natural"),
        ("A♠ K♥", "A♦ Q♣", "push"),
    ]
    return [
        check(
            f"outcome(player, dealer) with you {player}, dealer {dealer}",
            lambda player=player, dealer=dealer: rules.outcome(cards_from(player), cards_from(dealer)),
            repr(result),
        )
        for player, dealer, result in rounds
    ]


def payout_checks(rules):
    cases = [(10, "win", 10), (10, "lose", -10), (10, "push", 0), (10, "natural", 15), (5, "natural", 7)]
    return [check(f"payout({bet}, {result!r})", lambda bet=bet, result=result: rules.payout(bet, result), repr(chips)) for bet, result, chips in cases]


STEPS = [
    Step("new_deck", "step01_new_deck.py", "Put all 52 cards in the deck.",
         "Inside the loop over the suits, write a second loop: for rank in range(1, 14):, and append Card(rank=rank, suit=suit) in it. range(1, 14) stops just before 14.",
         "Press Deal, then Hit a few times: the cards come from a full deck now, always in the same order. The aces say 1: you'll fix that next.",
         new_deck_checks),
    Step("card_label", "step02_card_label.py", "Show A, J, Q and K on the cards.",
         "Check the rank with if card.rank == 1: return 'A', and the same for 11, 12 and 13. After those, return str(card.rank) for the number cards.",
         "Deal: the ace says A now. Hit until you get a jack, a queen and a king. Every round deals the same cards: you'll shuffle them next.",
         card_label_checks),
    Step("shuffle", "step03_shuffle.py", "Mix up the deck before each round.",
         "range(len(result) - 1, 0, -1) counts down from the last position to 1. Python swaps two items in one line: result[i], result[j] = result[j], result[i].",
         "Deal a few rounds: the cards are different every time. Look at the totals beside the hands: a king counts 13! You'll fix that next.",
         shuffle_checks),
    Step("card_value", "step04_card_value.py", "Count a jack, a queen or a king as 10.",
         "min(a, b) gives the smaller of two numbers, so min(card.rank, 10) is the rank, but never more than 10. An if works too.",
         "Deal a few rounds and look at the totals: J, Q and K count 10 now. An ace still counts 1: you'll fix that next.",
         card_value_checks),
    Step("hand_value", "step05_hand_value.py", "Let one ace count 11 when that doesn't take the hand over 21.",
         "any(card.rank == 1 for card in cards) is True if any of the cards is an ace. Or set a variable to True inside the loop when you come across one.",
         "Deal until you get an ace: with a 7 it makes 18. Hit, and when 11 would take you over 21, the ace counts 1 again.",
         hand_value_checks),
    Step("is_bust", "step06_is_bust.py", "Find out whether a hand is over 21.",
         "A comparison such as a > b is already True or False, so you can return it as it is, without an if.",
         "Hit until you go over 21: your hand says Bust, and the round ends at once. Every round still ends in a push: who wins comes in step 9.",
         is_bust_checks),
    Step("is_natural", "step07_is_natural.py", "Spot twenty-one in the first two cards.",
         "len(cards) is the number of cards. Put the two conditions together with and, which is True only when both are.",
         "Deal until you or the dealer get an ace with a 10, J, Q or K: the round ends at once, and the hand says Twenty-one. It can take a few rounds!",
         is_natural_checks),
    Step("dealer_should_hit", "step08_dealer_should_hit.py", "Make the dealer draw while under 17.",
         "One comparison with hand_value(cards) is enough. Is 17 itself under 17?",
         "Stand: the dealer turns over the hidden card, then draws one card at a time until reaching 17 or more. Sometimes that's one card too many!",
         dealer_should_hit_checks),
    Step("outcome", "step09_outcome.py", "Decide who won the round.",
         "Write the checks as ifs, one after the other, each with its own return. For the last one, put hand_value(player) and hand_value(dealer) in two variables and compare those.",
         "Play a few rounds: the table says who won each one. Your chips don't change yet: that's the last step.",
         outcome_checks),
    Step("payout", "step10_payout.py", "Win and lose chips.",
         "One if for each result, each with its own return. For a natural, return bet * 3 // 2.",
         "Your chips go up and down now, and a natural pays 3 to 2. Run out of chips and the game is over. Best remembers the most chips you ever had.",
         payout_checks),
]
